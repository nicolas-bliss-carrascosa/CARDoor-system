use std::{net::SocketAddr, sync::mpsc::Sender};

pub mod tcp_ctrl;

pub enum Request {
    Ping(PingData),
    Scan(ScanData),
}

#[derive(Debug, Clone)]
pub struct PingData {
    pub door_id: String,
}

#[derive(Debug, Clone)]
pub struct ScanData {
    pub door_id: String,
    pub user_id: String,
}

pub enum Response {
    Granted,
    Denied,
}

pub struct NetEvent {
    pub peer: SocketAddr,
    pub request: Request,
    pub reply: Sender<Response>,
}
