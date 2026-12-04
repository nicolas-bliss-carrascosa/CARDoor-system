use rusqlite;
use rusqlite::Connection;
use std::path::Path;
use std::time::SystemTime;
use std::{fs, time::UNIX_EPOCH};

use crate::network_ctrl::{PingData, ScanData};

pub struct Central<STATE> {
    _state: STATE,
}

// TODO: whole lotta unwraps... more error handling!
// TODO: pull out the paths to the db init query and the db to something in the config file
// TODO: fr fr testing!!

pub struct Empty;

pub struct Connected {
    // at this point the database is assumed to be up and functioning properly
    connection: Connection,
}

pub struct Stable {
    // at this point all the queries are prepared & everything is up and running!
    connection: Connection,
    queries: Query,
}

pub struct Query {
    log_scan: String,
    log_ping: String,
    check_auth: String,
    check_open: String,
    door_exists: String,
    user_exists: String,
    update_expected: String,
}

fn load_query_strings() -> Query {
    // should eventually be from the config or wtv
    let log_scan = fs::read_to_string(Path::new("../db/LogScan.sql")).unwrap();
    let log_ping = fs::read_to_string(Path::new("../db/LogPing.sql")).unwrap();
    let check_auth = fs::read_to_string(Path::new("../db/CheckAuth.sql")).unwrap();
    let check_open = fs::read_to_string(Path::new("../db/DoorOpenPublic.sql")).unwrap();
    let door_exists = fs::read_to_string(Path::new("../db/DoorExists.sql")).unwrap();
    let user_exists = fs::read_to_string(Path::new("../db/UserExists.sql")).unwrap();
    let update_expected = fs::read_to_string(Path::new("../db/UpdateExpected.sql")).unwrap();

    Query {
        log_scan,
        check_auth,
        log_ping,
        check_open,
        door_exists,
        user_exists,
        update_expected,
    }
}

fn load_database_init_query() -> std::io::Result<String> {
    fs::read_to_string(Path::new("../db/CARDatabase.sql"))
}

fn load_init_public_query() -> std::io::Result<String> {
    fs::read_to_string(Path::new("../db/InitPublicRole.sql"))
}

fn load_check_public_init_query() -> std::io::Result<String> {
    fs::read_to_string(Path::new("../db/CheckPublic.sql"))
}

fn current_time_unix() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_micros()
        .to_string()
}

impl Central<Empty> {
    pub fn new() -> Self {
        Central { _state: Empty }
    }

    fn get_connection() -> rusqlite::Result<Connection> {
        let db_path = Path::new("../db/database.db");
        let conn = rusqlite::Connection::open(db_path)?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        Ok(conn)
    }

    fn init_database(conn: &mut Connection, database_init_query: &String) -> rusqlite::Result<()> {
        conn.execute_batch(database_init_query)?;
        // oooh a constant! rn its 1. a blank database has 0
        conn.pragma_update(None, "user_version", 1)?;
        Ok(())
    }

    fn init_public(conn: &mut Connection, init_public_query: &String) -> rusqlite::Result<()> {
        conn.execute_batch(init_public_query)?;
        Ok(())
    }

    fn check_database_init(conn: &Connection) -> bool {
        let version = conn.query_one("SELECT user_version FROM pragma_user_version", [], |r| {
            r.get::<usize, i32>(0)
        });
        match version {
            Ok(x) if x >= 1 => true,
            Ok(_) => false,
            Err(e) => {
                eprintln!("Error while reading database user_version {:?}", e);
                return true; // this avoid future errors?
            }
        }
    }

    fn check_public_init(conn: &Connection) -> bool {
        let public_exists =
            conn.query_one(&load_check_public_init_query().unwrap(), [], |r| r.get(0));
        match public_exists {
            Ok(val) => val,
            Err(e) => {
                eprintln!("Error while checking if the public role exists {:?}", e);
                return false;
            }
        }
    }

    pub fn connect(self) -> Central<Connected> {
        // TODO: no more unwrap...
        let mut conn = Self::get_connection().unwrap();

        if !Self::check_database_init(&conn) {
            println!("Database not initialized: initializing");
            // should probably be something in-between re-init the database and do nothing...
            let _ = Self::init_database(&mut conn, &load_database_init_query().unwrap());
        }

        if !Self::check_public_init(&conn) {
            let _ = Self::init_public(&mut conn, &load_init_public_query().unwrap());
        }

        println!("Database Connected!");

        Central {
            _state: Connected { connection: conn },
        }
    }
}

impl Central<Connected> {
    fn cache_queries(&mut self, query: &Query) -> rusqlite::Result<()> {
        self._state
            .connection
            .prepare_cached(&query.log_scan)
            .unwrap();
        self._state
            .connection
            .prepare_cached(&query.log_ping)
            .unwrap();
        self._state
            .connection
            .prepare_cached(&query.check_auth)
            .unwrap();
        self._state
            .connection
            .prepare_cached(&query.check_open)
            .unwrap();
        self._state
            .connection
            .prepare_cached(&query.door_exists)
            .unwrap();
        self._state
            .connection
            .prepare_cached(&query.user_exists)
            .unwrap();
        Ok(())
    }

    pub fn prepare_queries(mut self) -> Central<Stable> {
        let query = load_query_strings();
        self.cache_queries(&query).unwrap();

        println!("Queries prepared for the database");

        Central {
            _state: Stable {
                connection: self._state.connection,
                queries: query,
            },
        }
    }
}

impl Central<Stable> {
    fn log_ping(&mut self, ping: PingData, response: String) {
        let mut command = match self
            ._state
            .connection
            .prepare_cached(&self._state.queries.log_ping)
        {
            Ok(a) => a,
            Err(e) => {
                eprintln!(
                    "Error in loading command to log:\nPing data: {:?}\nError: {}",
                    ping, e
                );
                return;
            }
        };

        let output = command.execute([
            ping.clone().door_id,
            current_time_unix(),
            response, // having this be a string is a little strange...
        ]);

        match output {
            Ok(_) => {}
            Err(e) => eprintln!(
                "Error in executing command to log:\nPing data: {:?}\nError: {}",
                ping, e
            ),
        }
    }

    fn log_scan(&mut self, scan: ScanData, response: bool) {
        let mut command = match self
            ._state
            .connection
            .prepare_cached(&self._state.queries.log_scan)
        {
            Ok(a) => a,
            Err(e) => {
                eprintln!(
                    "Error in loading command to log:\nScan data: {:?}\nError: {}",
                    scan, e
                );
                return;
            }
        };

        let nscan = scan.clone();
        let output = command.execute([
            nscan.door_id,
            nscan.user_id,
            current_time_unix(),
            response.to_string(),
        ]);

        match output {
            Ok(_) => {}
            Err(e) => eprintln!(
                "Error in executing command to log:\nScan data: {:?}\nError: {}",
                scan, e
            ),
        }
    }

    fn check_user_exists(&mut self, user_id: String) -> bool {
        let mut command = match self
            ._state
            .connection
            .prepare_cached(&self._state.queries.user_exists)
        {
            Ok(a) => a,
            Err(e) => {
                eprintln!("Boolean query UserExists didn't load.\nUser: {}\nError: {}", user_id, e);
                return false;
            }
        };

        match command.query_one([user_id.clone()], |r| r.get(0)) {
            Ok(val) => val,
            Err(e) => {
                eprintln!("Boolean query UserExists didn't work.\nUser: {}\nError: {}", user_id, e);
                false
            }
        }
    }

    fn check_door_exists(&mut self, door_id: String) -> bool {
        let mut command = match self
            ._state
            .connection
            .prepare_cached(&self._state.queries.door_exists)
        {
            Ok(a) => a,
            Err(e) => {
                eprintln!("Boolean query DoorExists didn't load.\nDoor: {}\nError: {}", door_id, e);
                return false;
            }
        };

        match command.query_one([door_id.clone()], |r| r.get(0)) {
            Ok(val) => val,
            Err(e) => {
                eprintln!("Boolean query DoorExists didn't work.\nDoor: {}\nError: {}", door_id, e);
                false
            }
        }
    }

    fn check_auth_query(&mut self, scan: ScanData) -> bool {
        // returns false "by default"
        let mut command = match self
            ._state
            .connection
            .prepare_cached(&self._state.queries.check_auth)
        {
            Ok(a) => a,
            Err(e) => {
                eprintln!("Boolean query CheckAuth didn't load.\nScan: {:?}\nError: {}", scan, e);
                return false;
            }
        };

        let nscan = scan.clone();
        match command.query_one([nscan.door_id, nscan.user_id], |r| r.get(0)) {
            Ok(val) => val,
            Err(e) => {
                eprintln!("Boolean query CheckAuth didn't work.\nScan: {:?}\nError: {}", scan, e);
                false
            }
        }
    }

    pub fn check_auth(&mut self, scan: ScanData) -> bool {
        if !self.check_door_exists(scan.door_id.clone())
            || !self.check_user_exists(scan.user_id.clone())
        {
            return false;
        }
        let response = self.check_auth_query(scan.clone());
        self.log_scan(scan, response);
        response
    }

    fn check_open_query(&mut self, ping: PingData) -> bool {
        let mut command = match self
            ._state
            .connection
            .prepare_cached(&self._state.queries.check_open)
        {
            Ok(a) => a,
            Err(e) => {
                eprintln!("Boolean query CheckPublic didn't load.\nPing: {:?}\nError: {}", ping, e);
                return false
            }
        };

        match command.query_one([ping.door_id.clone()], |r| r.get(0)) {
            Ok(val) => val,
            Err(e) => {
                eprintln!("Boolean query CheckPublic didn't work.\nPing: {:?}\nError: {}", ping, e);
                false
            }
        }
    }

    fn update_expected(&mut self, ping: PingData, public: bool) {
        let mut command = match self
            ._state
            .connection
            .prepare_cached(&self._state.queries.update_expected)
        {
            Ok(a) => a,
            Err(e) => {
                eprintln!("Error in loading command to update expected state.\nPing: {:?}\nPublic: {}\nError: {}", ping, public, e);
                return
            }
        };

        match command.execute([ping.door_id.clone(), public.to_string()]) {
            Ok(_) => {},
            Err(e) => {
                eprintln!("Error in updating expected state.\nPing: {:?}\n Public: {}\nError: {}", ping, public, e);
            }
        }
    }

    pub fn check_open(&mut self, ping: PingData) -> bool {
        if !self.check_door_exists(ping.door_id.clone()) {
            return false;
        }
        let response = self.check_open_query(ping.clone());
        // maybe should store something richer than response.to_string as the sent response
        self.log_ping(ping.clone(), response.to_string());
        // update the expected state
        self.update_expected(ping, response);
        response
    }
}
