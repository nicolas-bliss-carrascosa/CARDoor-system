pub const LOG_SCAN: &str = "INSERT INTO 'Logs' 
    (DoorId, UserId, Date, Result)
VALUES 
    (?1, ?2, ?3, ?4)";

pub const LOG_PING: &str = "INSERT INTO 'LivenessLog'
    (DoorId, Date, Sent)
VALUES 
    (?1, ?2, ?3)";

pub const CHECK_AUTH: &str = "-- assuming that the user and door exist, and are 2, 1 resp
SELECT EXISTS (
    SELECT 1
    FROM FacilityXRoleXTimeRange    AS frtr
    INNER JOIN Doors                AS d  
        USING (FacilityId)
    INNER JOIN UserXRole            AS ur 
        USING (RoleId)
    LEFT JOIN DoorXRole
        USING (DoorId, RoleID)
    WHERE DoorId = ?1
        AND UserId = ?2
        AND Allowed IS NOT FALSE
        AND strftime('%H:%M:%S', 'now')
            BETWEEN StartTime AND EndTime

    UNION
    SELECT 1
    FROM DoorXRoleXTimeRange        AS drtr
    INNER JOIN DoorXRole            as dr
        USING (DoorId)
    INNER JOIN UserXRole            AS ur 
        USING (RoleId)
    WHERE DoorId = ?1
        AND UserId = ?2
        AND Allowed = 1
        AND strftime('%H:%M:%S', 'now')
            BETWEEN StartTime AND EndTime 
)";

pub const CHECK_OPEN: &str = "-- assuming that the door exists, 
SELECT EXISTS (
    SELECT 1
    FROM FacilityXRole
    INNER JOIN Doors
        USING (FacilityId)
    INNER JOIN FacilityXRoleXTimeRange
        USING (FacilityId, RoleId)
    WHERE DoorId = ?1
        AND RoleId = 1 -- remember that 1 is hardcoded to be the public role!!
        AND strftime('%H:%M:%S', 'now')
            BETWEEN StartTime AND EndTime
    
    UNION
    SELECT 1
    FROM DoorXRole
    INNER JOIN DoorXRoleXTimeRange
        USING (DoorId, RoleId)
    WHERE DoorId = ?1
        AND RoleId = 1 -- remember that 1 is hardcoded to be the public role!!
        AND strftime('%H:%M:%S', 'now')
            BETWEEN StartTime AND EndTime 
)";

pub const DOOR_EXISTS: &str = "SELECT EXISTS (
    SELECT 1
    FROM Doors
    WHERE DoorId = ?1
)";

pub const USER_EXISTS: &str = "SELECT EXISTS (
    SELECT 1
    FROM Users
    WHERE UserId = ?1
)";

pub const UPDATE_EXPECTED: &str = "-- as always, assuming the door exists
UPDATE Doors
SET ExpectedState = ?2
WHERE DoorId = ?1";

pub const INIT_PUBLIC_ROLE: &str = "INSERT INTO 'Roles' 
    (RoleId, Description)
VALUES
    (1, \"The Public\")";

pub const CHECK_PUBLIC: &str = "SELECT EXISTS (
    SELECT 1
    FROM Roles
    WHERE RoleId = 1
)";
