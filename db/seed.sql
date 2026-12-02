BEGIN;

-- -- ---------------------------------------------------------------- users app
-- INSERT INTO "Users" ("UserId", "Name", "DateIssued") VALUES
--   (1, 'Alice Admin',    '2026-01-05 09:00:00'),
--   (2, 'Bob Employee',   '2026-02-10 09:00:00'),
--   (3, 'Carol Contract', '2026-03-01 09:00:00'),
--   (4, 'Dan Custodian',  '2026-03-15 09:00:00'),
--   (5, 'Eve Employee',   '2026-04-20 09:00:00'),
--   (6, 'Frank NewHire',  '2026-10-19 09:00:00');  -- no roles yet

-- INSERT INTO "Roles" ("RoleId", "description") VALUES
--   (1, 'Admin'),
--   (2, 'Employee'),
--   (3, 'Contractor'),
--   (4, 'Janitorial');

-- INSERT INTO "UserXRole" ("UserId", "UserRoleId", "DateIssued") VALUES
--   (1, 1, '2026-01-05 09:05:00'),
--   (2, 2, '2026-02-10 09:05:00'),
--   (3, 3, '2026-03-01 09:05:00'),
--   (4, 4, '2026-03-15 09:05:00'),
--   (5, 2, '2026-04-20 09:05:00');

-- -- ----------------------------------------------------------- facilities app
-- INSERT INTO "Facilities" ("FacilityId", "Name") VALUES
--   (1, 'Headquarters'),
--   (2, 'Warehouse');

-- -- ExpectedState: TRUE = expected locked
-- INSERT INTO "Doors" ("DoorId", "FacilityId", "Name", "ExpectedState") VALUES
--   (1, 1, 'HQ Front Entrance', TRUE),
--   (2, 1, 'HQ Server Room',    TRUE),
--   (3, 1, 'HQ Lab',            TRUE),
--   (4, 2, 'Warehouse Dock',    TRUE),
--   (5, 2, 'Warehouse Office',  TRUE),
--   (6, 2, 'Warehouse Cage',    TRUE);

-- -- Facility-wide access by role. NULL ValidFrom/ValidTo = unbounded.
-- INSERT INTO "FacilityXRole" ("FacilityId", "RoleId", "DateIssued", "ValidFrom", "ValidTo") VALUES
--   (1, 1, '2026-01-05 09:10:00', NULL,       NULL),        -- Admin: HQ, always
--   (2, 1, '2026-01-05 09:10:00', NULL,       NULL),        -- Admin: Warehouse, always
--   (1, 2, '2026-02-10 09:10:00', '08:00:00', '18:00:00'),  -- Employee: HQ, business hours
--   (2, 3, '2026-03-01 09:10:00', '07:00:00', '17:00:00'),  -- Contractor: Warehouse, daytime
--   (1, 4, '2026-03-15 09:10:00', '18:00:00', '23:59:59'),  -- Janitorial: HQ, evenings
--   (2, 4, '2026-03-15 09:10:00', '18:00:00', '23:59:59');  -- Janitorial: Warehouse, evenings

-- -- Exception layer: role -> single door
-- INSERT INTO "DoorXRole" ("RoleId", "DoorId", "Allowed", "DateIssued", "ValidFrom", "ValidTo") VALUES
--   (2, 3, TRUE,  '2026-02-10 09:15:00', '09:00:00', '17:00:00'),  -- Employee may use the Lab
--   (2, 2, FALSE, '2026-02-10 09:15:00', NULL,       NULL),        -- Employee denied Server Room
--   (3, 6, FALSE, '2026-03-01 09:15:00', NULL,       NULL),        -- Contractor denied Warehouse Cage
--   (4, 2, FALSE, '2026-03-15 09:15:00', NULL,       NULL);        -- Janitorial denied Server Room

-- -- Exception layer: user -> single door
-- INSERT INTO "UserXDoor" ("UserId", "DoorId", "Allowed", "DateIssued", "ValidFrom", "ValidTo") VALUES
--   (2, 2, TRUE,  '2026-05-01 10:00:00', NULL,       NULL),        -- Bob granted Server Room
--   (3, 1, TRUE,  '2026-03-01 09:20:00', '08:00:00', '17:00:00'),  -- Carol granted HQ front door
--   (5, 3, FALSE, '2026-09-01 10:00:00', NULL,       NULL);        -- Eve revoked from Lab

-- ------------------------------------------------------------ dashboard app
-- Door access attempts (Result: TRUE = granted)
-- INSERT INTO "Logs" ("DoorId", "UserId", "Date", "Result") VALUES
--   (1, 1, '2026-11-19 08:02:11', TRUE),
--   (1, 2, '2026-11-19 08:15:40', TRUE),
--   (1, 5, '2026-11-19 08:31:05', TRUE),
--   (3, 2, '2026-11-19 09:11:22', TRUE),
--   (3, 5, '2026-11-19 09:12:57', FALSE),   -- Eve revoked from Lab
--   (2, 2, '2026-11-19 11:03:18', TRUE),    -- Bob's Server Room exception
--   (2, 5, '2026-11-19 11:03:44', FALSE),
--   (4, 3, '2026-11-19 07:05:30', TRUE),
--   (6, 3, '2026-11-19 07:42:09', FALSE),   -- Contractor denied Cage
--   (5, 1, '2026-11-19 11:00:00', TRUE),
--   (1, 6, '2026-11-19 09:30:12', FALSE),   -- Frank has no roles
--   (1, 4, '2026-11-18 18:45:03', TRUE),
--   (2, 4, '2026-11-18 19:11:51', FALSE);   -- Janitorial denied Server Room

-- -- Door heartbeat messages
-- INSERT INTO "LivenessLog" ("DoorId", "Date", "Sent") VALUES
--   (1, '2026-11-17 11:00:00', 'PING'),
--   (1, '2026-11-18 11:05:00', 'PING'),
--   (2, '2026-11-19 11:00:00', 'PING'),
--   (3, '2026-11-20 11:00:00', 'PING'),
--   (4, '2026-11-21 11:00:00', 'PING'),
--   (5, '2026-11-22 11:00:00', 'PING'),
--   (6, '2026-11-23 10:00:00', 'PING');   -- Cage has gone quiet since 10:00


-- INSERT INTO "Logs" ("DoorId", "UserId", "Date", "Result") VALUES
--   (1, 1, '2026-11-19 08:02:11', TRUE),
--   (1, 2, '2026-11-19 08:15:40', TRUE),
--   (1, 5, '2026-11-19 08:31:05', TRUE),
--   (3, 2, '2026-11-19 09:11:22', TRUE),
--   (3, 5, '2026-11-19 09:12:57', FALSE),   -- Eve revoked from Lab
--   (2, 2, '2026-11-19 11:03:18', TRUE),    -- Bob's Server Room exception
--   (2, 5, '2026-11-19 11:03:44', FALSE),
--   (4, 3, '2026-11-19 07:05:30', TRUE),
--   (6, 3, '2026-11-19 07:42:09', FALSE),   -- Contractor denied Cage
--   (5, 1, '2026-11-19 11:00:00', TRUE),
--   (1, 6, '2026-11-19 09:30:12', FALSE),   -- Frank has no roles
--   (1, 4, '2026-11-18 18:45:03', TRUE),
--   (2, 4, '2026-11-18 19:11:51', FALSE);   -- Janitorial denied Server Room
INSERT INTO "Logs" ("DoorId", "UserId", "Date", "Result") VALUES
  -- Mon 11-23
  (1, 1, '2026-11-23 07:55:18', TRUE),
  (1, 2, '2026-11-23 08:10:44', TRUE),
  (1, 7, '2026-11-23 08:22:31', TRUE),
  (3, 2, '2026-11-23 09:05:12', TRUE),
  (3, 5, '2026-11-23 09:40:27', FALSE),   -- Eve still revoked from Lab
  (4, 3, '2026-11-23 07:03:50', TRUE),
  (1, 4, '2026-11-23 18:30:09', TRUE),

  -- Tue 11-24
  (1, 1, '2026-11-24 08:01:33', TRUE),
  (2, 2, '2026-11-24 10:14:02', TRUE),    -- Bob's Server Room exception
  (5, 1, '2026-11-24 11:00:41', TRUE),
  (1, 5, '2026-11-24 08:47:19', TRUE),
  (1, 6, '2026-11-24 09:12:55', FALSE),   -- Frank has no roles
  (1, 7, '2026-11-24 08:30:06', TRUE),
  (2, 4, '2026-11-24 19:02:38', FALSE),   -- Janitorial denied Server Room

  -- SUSPICIOUS: Frank (6) hits four doors in 12 seconds at 2 AM, all denied
  (1, 6, '2026-11-25 02:14:03', FALSE),
  (2, 6, '2026-11-25 02:14:07', FALSE),
  (3, 6, '2026-11-25 02:14:11', FALSE),
  (6, 6, '2026-11-25 02:14:15', FALSE),

  -- Wed 11-25
  (1, 1, '2026-11-25 07:58:44', TRUE),
  (1, 2, '2026-11-25 08:20:13', TRUE),
  (3, 7, '2026-11-25 13:25:50', TRUE),
  (6, 3, '2026-11-25 07:44:21', FALSE),   -- Contractor denied Cage
  (4, 3, '2026-11-25 07:06:12', TRUE),
  (5, 5, '2026-11-25 15:18:36', TRUE),

  -- Thu 11-26 (Thanksgiving, light traffic)
  (1, 1, '2026-11-26 09:10:02', TRUE),
  (2, 1, '2026-11-26 09:14:48', TRUE),
  (1, 4, '2026-11-26 17:55:30', TRUE),

  -- Fri 11-27
  (1, 2, '2026-11-27 08:05:27', TRUE),
  (3, 2, '2026-11-27 09:20:15', TRUE),
  (3, 5, '2026-11-27 09:21:02', FALSE),   -- Eve again
  (1, 7, '2026-11-27 08:40:59', TRUE),
  (5, 1, '2026-11-27 11:00:23', TRUE),

  -- SUSPICIOUS: contractor (3) probing the Cage, Server Room and Lab in 8 seconds
  (6, 3, '2026-11-27 23:41:02', FALSE),
  (2, 3, '2026-11-27 23:41:06', FALSE),
  (3, 3, '2026-11-27 23:41:10', FALSE),

  -- Sat 11-28
  (1, 1, '2026-11-28 10:15:40', TRUE),
  (4, 3, '2026-11-28 07:09:33', TRUE),
  (1, 4, '2026-11-28 19:20:11', TRUE),

  -- SUSPICIOUS: Eve (5) tries Lab, Server Room, Cage, then back to Lab within 9 seconds
  (3, 5, '2026-11-29 01:32:20', FALSE),
  (2, 5, '2026-11-29 01:32:24', FALSE),
  (6, 5, '2026-11-29 01:32:27', FALSE),
  (3, 5, '2026-11-29 01:32:29', FALSE),

  -- Sun 11-29
  (1, 1, '2026-11-29 12:02:45', TRUE),
  (2, 2, '2026-11-29 12:30:18', TRUE),

  -- Mon 11-30
  (1, 1, '2026-11-30 07:57:09', TRUE),
  (1, 2, '2026-11-30 08:12:36', TRUE),
  (1, 7, '2026-11-30 08:25:51', TRUE),
  (3, 7, '2026-11-30 10:05:14', TRUE),
  (2, 2, '2026-11-30 11:03:40', TRUE),
  (2, 5, '2026-11-30 11:04:02', FALSE),
  (1, 6, '2026-11-30 09:08:27', FALSE),   -- Frank has no roles
  (4, 3, '2026-11-30 07:04:58', TRUE),
  (1, 4, '2026-11-30 16:45:20', TRUE);

COMMIT;