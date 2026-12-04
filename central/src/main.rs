mod config;
mod network_ctrl;
mod sql_ctrl;

use std::{
    sync::{
        mpsc::{Sender, TryRecvError},
        Arc,
    },
    thread,
    time::Duration,
};

use network_ctrl::tcp_ctrl;

use crate::{
    config::{read_config, Configurations},
    network_ctrl::{Request, Response},
    sql_ctrl::{Central, Empty},
};

mod demo_database;

fn main() {
    let configs = Arc::new(read_config("config.toml").unwrap());

    let net = match tcp_ctrl::start(
        &format!("{}:{}", &configs.ip_address, &configs.port),
        &configs,
    ) {
        Ok(n) => n,
        Err(e) => {
            panic!("Network failed to start: {e}")
        }
    };
    println!("Listening!!");

    // let database = Central::<Empty>::new(&configs);
    // let database = database.connect();
    // let mut database = database.prepare_queries();

    demo_database::test();
}
