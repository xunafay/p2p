use std::{collections::HashMap, pin::Pin, task::Poll, time::Duration};

use crate::{
    behaviour::Event,
    messages::messages::Message,
    protocol::{self, AutomergeCodec, MAX_MESSAGE_SIZE, PROTOCOL_NAME},
};
use anyhow::Result;
use asynchronous_codec::Framed;
use futures::{AsyncWriteExt, TryFutureExt};
use futures_bounded::Delay;
use libp2p::{
    PeerId, Stream, StreamProtocol,
    core::upgrade::{DeniedUpgrade, ReadyUpgrade},
    futures::future::BoxFuture,
    relay::client::new,
    swarm::{
        ConnectionHandler, ConnectionHandlerEvent, SubstreamProtocol,
        handler::{ConnectionEvent, FullyNegotiatedInbound, FullyNegotiatedOutbound},
    },
};
use quick_protobuf::message;
use tracing::warn;

#[derive(Debug)]
pub enum Command {
    StartSync {
        document_id: String,
        peer: PeerId,
    },
    SendChanges {
        document_id: String,
        changes: Vec<u8>,
        peer: PeerId,
    },
    BroadcastChanges {
        document_id: String,
        changes: Vec<u8>,
    },
    RequestSync {
        document_id: String,
        peer: PeerId,
    },
}

/// Event from behaviour to the connection handler
#[derive(Debug)]
pub enum InEvent {
    DocumentChanged { document_id: String },
}

pub struct Handler {
    pending_events: Vec<Event>,
    message_queue: Vec<Message>,
    inbound_state: Option<InboundState>,
    outbound_substream: Option<OutboundState>,
    known_documents: Option<Vec<String>>,
    sync_states: HashMap<String, automerge::sync::State>,
    active_streams: futures_bounded::FuturesSet<Result<Success>>,
    is_establishing_outbound_stream: bool,
}

const MAX_CONCURRENT_STREAMS_PER_CONNECTION: usize = 10;

impl Handler {
    pub fn new() -> Self {
        Handler {
            pending_events: Vec::new(),
            message_queue: Vec::new(),
            inbound_state: None,
            outbound_substream: None,
            known_documents: None,
            sync_states: HashMap::new(),
            active_streams: futures_bounded::FuturesSet::new(
                || Delay::tokio(Duration::from_secs(60)),
                MAX_CONCURRENT_STREAMS_PER_CONNECTION,
            ),
            is_establishing_outbound_stream: false,
        }
    }
}

impl ConnectionHandler for Handler {
    type FromBehaviour = InEvent;
    type ToBehaviour = Event;
    type InboundProtocol = ReadyUpgrade<StreamProtocol>;
    type OutboundProtocol = ReadyUpgrade<StreamProtocol>;
    type InboundOpenInfo = ();
    type OutboundOpenInfo = ();

    fn listen_protocol(
        &self,
    ) -> libp2p::swarm::SubstreamProtocol<Self::InboundProtocol, Self::InboundOpenInfo> {
        SubstreamProtocol::new(ReadyUpgrade::new(PROTOCOL_NAME), ())
    }

    fn poll(
        &mut self,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<
        libp2p::swarm::ConnectionHandlerEvent<
            Self::OutboundProtocol,
            Self::OutboundOpenInfo,
            Self::ToBehaviour,
        >,
    > {
        if let Some(event) = self.pending_events.pop() {
            return Poll::Ready(ConnectionHandlerEvent::NotifyBehaviour(event));
        }

        // Determine if we need to create the outbound stream
        if !self.message_queue.is_empty()
            && self.outbound_substream.is_none()
            && !self.is_establishing_outbound_stream
        {
            self.is_establishing_outbound_stream = true;
            tracing::debug!("Requesting outbound substream for sending messages");
            return Poll::Ready(ConnectionHandlerEvent::OutboundSubstreamRequest {
                protocol: SubstreamProtocol::new(
                    ReadyUpgrade::<StreamProtocol>::new(PROTOCOL_NAME),
                    (),
                ),
            });
        }

        // Process outbound streams
        loop {
            match self.outbound_substream.replace(OutboundState::Poisoned) {
                Some(OutboundState::WaitingMessage(substream)) => {
                    if let Some(message) = self.message_queue.pop() {
                        self.outbound_substream =
                            Some(OutboundState::WaitingSend(substream, message));
                        continue;
                    } else {
                        self.outbound_substream = Some(OutboundState::WaitingMessage(substream));
                        break;
                    }
                }
                Some(OutboundState::WaitingSend(substream, message)) => {
                    // match protocol::send(&mut substream, message).await {
                    //     Ok(_) => {
                    //         self.outbound_substream = Some(OutboundState::WaitingFlush(substream));
                    //         continue;
                    //     }
                    //     Err(e) => {
                    //         tracing::error!("Error sending message: {:?}", e);
                    //         self.outbound_substream = Some(OutboundState::Poisoned);
                    //         break;
                    //     }
                    // }
                }
                Some(OutboundState::WaitingFlush(mut substream)) => {
                    // match substream.flush().await {
                    //     Ok(_) => {
                    //         self.outbound_substream = Some(OutboundState::WaitingMessage(substream));
                    //         continue;
                    //     }
                    //     Err(e) => {
                    //         tracing::error!("Error flushing message: {:?}", e);
                    //         self.outbound_substream = Some(OutboundState::Poisoned);
                    //         break;
                    //     }
                    // }
                }
                Some(OutboundState::Poisoned) | None => {
                    break;
                }
            }
        }

        Poll::Pending
    }

    fn on_behaviour_event(&mut self, event: Self::FromBehaviour) {
        warn!("Received behaviour event: {:?}", event);
    }

    fn on_connection_event(
        &mut self,
        event: libp2p::swarm::handler::ConnectionEvent<
            Self::InboundProtocol,
            Self::OutboundProtocol,
            Self::InboundOpenInfo,
            Self::OutboundOpenInfo,
        >,
    ) {
        match event {
            ConnectionEvent::FullyNegotiatedInbound(FullyNegotiatedInbound {
                protocol, ..
            }) => {
                self.inbound_state = Some(InboundState::WaitingInput(Framed::new(
                    protocol,
                    AutomergeCodec::new(MAX_MESSAGE_SIZE),
                )));
            }
            ConnectionEvent::FullyNegotiatedOutbound(FullyNegotiatedOutbound {
                protocol, ..
            }) => {
                self.outbound_substream = Some(OutboundState::WaitingMessage(Framed::new(
                    protocol,
                    AutomergeCodec::new(MAX_MESSAGE_SIZE),
                )));
            }
            _ => {
                warn!("Other connection event: {:?}", event);
            }
        }
    }
}

type ResponseFuture = BoxFuture<'static, Result<Stream, Message>>;

/// State of the inbound connection
enum InboundState {
    /// Waiting for a message from the remote, the idle state of a stream
    WaitingInput(Framed<Stream, AutomergeCodec>),
    /// Stream is being closed
    Closing(Framed<Stream, AutomergeCodec>),
    /// An error occurred and the handler is poisoned
    Poisoned,
}

enum OutboundState {
    /// Waiting for a message to send, the idle state of a stream
    WaitingMessage(Framed<Stream, AutomergeCodec>),
    /// Waiting to send a message
    WaitingSend(Framed<Stream, AutomergeCodec>, Message),
    /// Waiting for the message to arrive at the remote
    WaitingFlush(Framed<Stream, AutomergeCodec>),
    /// An error occurred and the handler is poisoned
    Poisoned,
}

enum Success {
    SentRequestAvailableDocuments,
}
