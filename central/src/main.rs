mod network_ctrl;
mod sql_ctrl;

use std::{sync::mpsc::{Sender, TryRecvError}, thread, time::Duration};

use network_ctrl::tcp_ctrl;

use crate::{network_ctrl::{Request, Response}, sql_ctrl::{Empty, Central}};

mod demo_database;

fn main() {
    demo_database::test();
    let net = match tcp_ctrl::start("127.0.0.1:7000") {
        Ok(n) => n,
        Err(e) => { panic!("Network failed to start: {e}") }
    };
     println!("Listenning!!");

     let database = Central::<Empty>::new();
     let database = database.connect();
     let mut database = database.prepare_queries();
}