mod network_ctrl;
//mod sql_ctrl;
mod config;

use std::{sync::{Arc, mpsc::{Sender, TryRecvError}}, thread, time::Duration};

use network_ctrl::tcp_ctrl;

use crate::{config::{Configurations, read_config}, network_ctrl::{Request, Response}};

fn main() {
    let configs = Arc::new(read_config("config.toml").unwrap());

    let net = match tcp_ctrl::start(&format!("{}:{}", &configs.ip_address, &configs.port), &configs) {
        Ok(n) => n,
        Err(e) => { panic!("Network failed to start: {e}") }
    };
    println!("Listening!!");

    //let database = Central::<Empty>::new();
    //let database = database.connect();
    //let mut database = database.prepare_queries();
}
