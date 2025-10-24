// Automatically generated rust module for 'messages.proto' file

#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(unused_imports)]
#![allow(unknown_lints)]
#![allow(clippy::all)]
#![cfg_attr(rustfmt, rustfmt_skip)]


use quick_protobuf::{MessageInfo, MessageRead, MessageWrite, BytesReader, Writer, WriterBackend, Result};
use quick_protobuf::sizeofs::*;
use super::*;

#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct DocumentSyncMessage {
    pub id: String,
    pub message: Vec<u8>,
}

impl<'a> MessageRead<'a> for DocumentSyncMessage {
    fn from_reader(r: &mut BytesReader, bytes: &'a [u8]) -> Result<Self> {
        let mut msg = Self::default();
        while !r.is_eof() {
            match r.next_tag(bytes) {
                Ok(10) => msg.id = r.read_string(bytes)?.to_owned(),
                Ok(18) => msg.message = r.read_bytes(bytes)?.to_owned(),
                Ok(t) => { r.read_unknown(bytes, t)?; }
                Err(e) => return Err(e),
            }
        }
        Ok(msg)
    }
}

impl MessageWrite for DocumentSyncMessage {
    fn get_size(&self) -> usize {
        0
        + if self.id == String::default() { 0 } else { 1 + sizeof_len((&self.id).len()) }
        + if self.message.is_empty() { 0 } else { 1 + sizeof_len((&self.message).len()) }
    }

    fn write_message<W: WriterBackend>(&self, w: &mut Writer<W>) -> Result<()> {
        if self.id != String::default() { w.write_with_tag(10, |w| w.write_string(&**&self.id))?; }
        if !self.message.is_empty() { w.write_with_tag(18, |w| w.write_bytes(&**&self.message))?; }
        Ok(())
    }
}

#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct DocumentSyncError {
    pub id: String,
    pub reason: Option<messages::SyncErrorReason>,
}

impl<'a> MessageRead<'a> for DocumentSyncError {
    fn from_reader(r: &mut BytesReader, bytes: &'a [u8]) -> Result<Self> {
        let mut msg = Self::default();
        while !r.is_eof() {
            match r.next_tag(bytes) {
                Ok(10) => msg.id = r.read_string(bytes)?.to_owned(),
                Ok(18) => msg.reason = Some(r.read_message::<messages::SyncErrorReason>(bytes)?),
                Ok(t) => { r.read_unknown(bytes, t)?; }
                Err(e) => return Err(e),
            }
        }
        Ok(msg)
    }
}

impl MessageWrite for DocumentSyncError {
    fn get_size(&self) -> usize {
        0
        + if self.id == String::default() { 0 } else { 1 + sizeof_len((&self.id).len()) }
        + self.reason.as_ref().map_or(0, |m| 1 + sizeof_len((m).get_size()))
    }

    fn write_message<W: WriterBackend>(&self, w: &mut Writer<W>) -> Result<()> {
        if self.id != String::default() { w.write_with_tag(10, |w| w.write_string(&**&self.id))?; }
        if let Some(ref s) = self.reason { w.write_with_tag(18, |w| w.write_message(s))?; }
        Ok(())
    }
}

#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SyncErrorReason {
    pub reason: messages::mod_SyncErrorReason::Reason,
    pub details: String,
}

impl<'a> MessageRead<'a> for SyncErrorReason {
    fn from_reader(r: &mut BytesReader, bytes: &'a [u8]) -> Result<Self> {
        let mut msg = Self::default();
        while !r.is_eof() {
            match r.next_tag(bytes) {
                Ok(8) => msg.reason = r.read_enum(bytes)?,
                Ok(18) => msg.details = r.read_string(bytes)?.to_owned(),
                Ok(t) => { r.read_unknown(bytes, t)?; }
                Err(e) => return Err(e),
            }
        }
        Ok(msg)
    }
}

impl MessageWrite for SyncErrorReason {
    fn get_size(&self) -> usize {
        0
        + if self.reason == messages::mod_SyncErrorReason::Reason::UNKNOWN { 0 } else { 1 + sizeof_varint(*(&self.reason) as u64) }
        + if self.details == String::default() { 0 } else { 1 + sizeof_len((&self.details).len()) }
    }

    fn write_message<W: WriterBackend>(&self, w: &mut Writer<W>) -> Result<()> {
        if self.reason != messages::mod_SyncErrorReason::Reason::UNKNOWN { w.write_with_tag(8, |w| w.write_enum(*&self.reason as i32))?; }
        if self.details != String::default() { w.write_with_tag(18, |w| w.write_string(&**&self.details))?; }
        Ok(())
    }
}

pub mod mod_SyncErrorReason {


#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Reason {
    UNKNOWN = 0,
    INVALID_MESSAGE = 1,
    DOCUMENT_NOT_FOUND = 2,
    INTERNAL_ERROR = 3,
}

impl Default for Reason {
    fn default() -> Self {
        Reason::UNKNOWN
    }
}

impl From<i32> for Reason {
    fn from(i: i32) -> Self {
        match i {
            0 => Reason::UNKNOWN,
            1 => Reason::INVALID_MESSAGE,
            2 => Reason::DOCUMENT_NOT_FOUND,
            3 => Reason::INTERNAL_ERROR,
            _ => Self::default(),
        }
    }
}

impl<'a> From<&'a str> for Reason {
    fn from(s: &'a str) -> Self {
        match s {
            "UNKNOWN" => Reason::UNKNOWN,
            "INVALID_MESSAGE" => Reason::INVALID_MESSAGE,
            "DOCUMENT_NOT_FOUND" => Reason::DOCUMENT_NOT_FOUND,
            "INTERNAL_ERROR" => Reason::INTERNAL_ERROR,
            _ => Self::default(),
        }
    }
}

}

#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct AvailableDocuments {
    pub ids: Vec<String>,
}

impl<'a> MessageRead<'a> for AvailableDocuments {
    fn from_reader(r: &mut BytesReader, bytes: &'a [u8]) -> Result<Self> {
        let mut msg = Self::default();
        while !r.is_eof() {
            match r.next_tag(bytes) {
                Ok(10) => msg.ids.push(r.read_string(bytes)?.to_owned()),
                Ok(t) => { r.read_unknown(bytes, t)?; }
                Err(e) => return Err(e),
            }
        }
        Ok(msg)
    }
}

impl MessageWrite for AvailableDocuments {
    fn get_size(&self) -> usize {
        0
        + self.ids.iter().map(|s| 1 + sizeof_len((s).len())).sum::<usize>()
    }

    fn write_message<W: WriterBackend>(&self, w: &mut Writer<W>) -> Result<()> {
        for s in &self.ids { w.write_with_tag(10, |w| w.write_string(&**s))?; }
        Ok(())
    }
}

#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct RequestAvailableDocuments { }

impl<'a> MessageRead<'a> for RequestAvailableDocuments {
    fn from_reader(r: &mut BytesReader, _: &[u8]) -> Result<Self> {
        r.read_to_end();
        Ok(Self::default())
    }
}

impl MessageWrite for RequestAvailableDocuments { }

#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct RequestDocument {
    pub id: String,
}

impl<'a> MessageRead<'a> for RequestDocument {
    fn from_reader(r: &mut BytesReader, bytes: &'a [u8]) -> Result<Self> {
        let mut msg = Self::default();
        while !r.is_eof() {
            match r.next_tag(bytes) {
                Ok(10) => msg.id = r.read_string(bytes)?.to_owned(),
                Ok(t) => { r.read_unknown(bytes, t)?; }
                Err(e) => return Err(e),
            }
        }
        Ok(msg)
    }
}

impl MessageWrite for RequestDocument {
    fn get_size(&self) -> usize {
        0
        + if self.id == String::default() { 0 } else { 1 + sizeof_len((&self.id).len()) }
    }

    fn write_message<W: WriterBackend>(&self, w: &mut Writer<W>) -> Result<()> {
        if self.id != String::default() { w.write_with_tag(10, |w| w.write_string(&**&self.id))?; }
        Ok(())
    }
}

#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Document {
    pub id: String,
    pub document: Vec<u8>,
}

impl<'a> MessageRead<'a> for Document {
    fn from_reader(r: &mut BytesReader, bytes: &'a [u8]) -> Result<Self> {
        let mut msg = Self::default();
        while !r.is_eof() {
            match r.next_tag(bytes) {
                Ok(10) => msg.id = r.read_string(bytes)?.to_owned(),
                Ok(18) => msg.document = r.read_bytes(bytes)?.to_owned(),
                Ok(t) => { r.read_unknown(bytes, t)?; }
                Err(e) => return Err(e),
            }
        }
        Ok(msg)
    }
}

impl MessageWrite for Document {
    fn get_size(&self) -> usize {
        0
        + if self.id == String::default() { 0 } else { 1 + sizeof_len((&self.id).len()) }
        + if self.document.is_empty() { 0 } else { 1 + sizeof_len((&self.document).len()) }
    }

    fn write_message<W: WriterBackend>(&self, w: &mut Writer<W>) -> Result<()> {
        if self.id != String::default() { w.write_with_tag(10, |w| w.write_string(&**&self.id))?; }
        if !self.document.is_empty() { w.write_with_tag(18, |w| w.write_bytes(&**&self.document))?; }
        Ok(())
    }
}

#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Message {
    pub protocol_version: String,
    pub agent_version: String,
    pub MessageType: messages::mod_Message::OneOfMessageType,
}

impl<'a> MessageRead<'a> for Message {
    fn from_reader(r: &mut BytesReader, bytes: &'a [u8]) -> Result<Self> {
        let mut msg = Self::default();
        while !r.is_eof() {
            match r.next_tag(bytes) {
                Ok(802) => msg.protocol_version = r.read_string(bytes)?.to_owned(),
                Ok(810) => msg.agent_version = r.read_string(bytes)?.to_owned(),
                Ok(10) => msg.MessageType = messages::mod_Message::OneOfMessageType::sync_message(r.read_message::<messages::DocumentSyncMessage>(bytes)?),
                Ok(18) => msg.MessageType = messages::mod_Message::OneOfMessageType::sync_error(r.read_message::<messages::DocumentSyncError>(bytes)?),
                Ok(26) => msg.MessageType = messages::mod_Message::OneOfMessageType::available_documents(r.read_message::<messages::AvailableDocuments>(bytes)?),
                Ok(34) => msg.MessageType = messages::mod_Message::OneOfMessageType::request_available_documents(r.read_message::<messages::RequestAvailableDocuments>(bytes)?),
                Ok(42) => msg.MessageType = messages::mod_Message::OneOfMessageType::request_document(r.read_message::<messages::RequestDocument>(bytes)?),
                Ok(50) => msg.MessageType = messages::mod_Message::OneOfMessageType::document(r.read_message::<messages::Document>(bytes)?),
                Ok(t) => { r.read_unknown(bytes, t)?; }
                Err(e) => return Err(e),
            }
        }
        Ok(msg)
    }
}

impl MessageWrite for Message {
    fn get_size(&self) -> usize {
        0
        + if self.protocol_version == String::default() { 0 } else { 2 + sizeof_len((&self.protocol_version).len()) }
        + if self.agent_version == String::default() { 0 } else { 2 + sizeof_len((&self.agent_version).len()) }
        + match self.MessageType {
            messages::mod_Message::OneOfMessageType::sync_message(ref m) => 1 + sizeof_len((m).get_size()),
            messages::mod_Message::OneOfMessageType::sync_error(ref m) => 1 + sizeof_len((m).get_size()),
            messages::mod_Message::OneOfMessageType::available_documents(ref m) => 1 + sizeof_len((m).get_size()),
            messages::mod_Message::OneOfMessageType::request_available_documents(ref m) => 1 + sizeof_len((m).get_size()),
            messages::mod_Message::OneOfMessageType::request_document(ref m) => 1 + sizeof_len((m).get_size()),
            messages::mod_Message::OneOfMessageType::document(ref m) => 1 + sizeof_len((m).get_size()),
            messages::mod_Message::OneOfMessageType::None => 0,
    }    }

    fn write_message<W: WriterBackend>(&self, w: &mut Writer<W>) -> Result<()> {
        if self.protocol_version != String::default() { w.write_with_tag(802, |w| w.write_string(&**&self.protocol_version))?; }
        if self.agent_version != String::default() { w.write_with_tag(810, |w| w.write_string(&**&self.agent_version))?; }
        match self.MessageType {            messages::mod_Message::OneOfMessageType::sync_message(ref m) => { w.write_with_tag(10, |w| w.write_message(m))? },
            messages::mod_Message::OneOfMessageType::sync_error(ref m) => { w.write_with_tag(18, |w| w.write_message(m))? },
            messages::mod_Message::OneOfMessageType::available_documents(ref m) => { w.write_with_tag(26, |w| w.write_message(m))? },
            messages::mod_Message::OneOfMessageType::request_available_documents(ref m) => { w.write_with_tag(34, |w| w.write_message(m))? },
            messages::mod_Message::OneOfMessageType::request_document(ref m) => { w.write_with_tag(42, |w| w.write_message(m))? },
            messages::mod_Message::OneOfMessageType::document(ref m) => { w.write_with_tag(50, |w| w.write_message(m))? },
            messages::mod_Message::OneOfMessageType::None => {},
    }        Ok(())
    }
}

pub mod mod_Message {

use super::*;

#[derive(Debug, PartialEq, Clone)]
pub enum OneOfMessageType {
    sync_message(messages::DocumentSyncMessage),
    sync_error(messages::DocumentSyncError),
    available_documents(messages::AvailableDocuments),
    request_available_documents(messages::RequestAvailableDocuments),
    request_document(messages::RequestDocument),
    document(messages::Document),
    None,
}

impl Default for OneOfMessageType {
    fn default() -> Self {
        OneOfMessageType::None
    }
}

}

