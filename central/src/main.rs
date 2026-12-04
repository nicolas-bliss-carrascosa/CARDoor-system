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

    let database = Central::<Empty>::new(&configs);
    let database = database.connect();
    let mut database = database.prepare_queries();

    loop {
        loop {
            match net.events.try_recv() {
                Ok(ev) => {
                    match ev.request {

                        Request::Ping(ping_data) => {
                            println!("{} sent a PING from door {}", ev.peer, ping_data.door_id);
                            let _ = ev.reply.send(match database.check_open(ping_data) {
                                true => Response::Granted,
                                false => Response::Denied
                            });
                        }

                        Request::Scan(scan_data) => {
                            println!("{} sent a SCAN from door {} by user {}", ev.peer, scan_data.door_id, scan_data.user_id);
                            let _ = ev.reply.send(match database.check_auth(scan_data){
                                true => Response::Granted,
                                false => Response::Denied,
                            });
                        }
                    }
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    eprintln!("Network layer disconnected????");
                    return;
                }
            }
        }
        thread::sleep(Duration::from_millis(10));
    }
}
