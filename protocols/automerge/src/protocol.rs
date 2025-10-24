use anyhow::Result;
use asynchronous_codec::{Encoder, Framed, FramedRead};
use futures::{
    SinkExt, StreamExt,
    io::{AsyncRead, AsyncWrite},
};
use libp2p::StreamProtocol;

use crate::messages::messages::Message;

pub const PROTOCOL_NAME: StreamProtocol = StreamProtocol::new("/automerge/0.0.1");
pub const MAX_MESSAGE_SIZE: usize = 1024 * 1024; // 1 MB
pub const MAX_DOCUMENT_MESSAGE_SIZE: usize = 10 * 1024 * 1024 * 100; // 100 MB

impl Message {
    pub fn with_protocol() -> Self {
        Message {
            protocol_version: PROTOCOL_NAME.to_string().into(),
            ..Default::default()
        }
    }
}

pub type AutomergeCodec = quick_protobuf_codec::Codec<Message>;

pub(crate) async fn send<S, C>(framed: &mut Framed<S, C>, message: C::Item<'_>) -> Result<()>
where
    S: AsyncWrite + Unpin,
    C: Encoder,
    C::Error: std::error::Error + Send + Sync + 'static,
{
    framed.send(message).await?;
    framed.close().await?;
    Ok(())
}

pub(crate) async fn recv<S>(stream: S) -> Result<Message>
where
    S: AsyncRead + Unpin,
{
    let mut framed = FramedRead::new(
        stream,
        quick_protobuf_codec::Codec::<Message>::new(MAX_MESSAGE_SIZE),
    );

    let message = framed.next().await.expect("Received empty message")?;
    Ok(message)
}
