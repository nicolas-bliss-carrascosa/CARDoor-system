# CARDoor-system
A set of integrated utilities to manage RFID readers and door locks with an intuitive UI.

## Structure

### /sensor-client

### /sensor

### /central

The central server. Fields requests from sensors, queries the database, and writes to `Logs` and `LivenessLogs`

### /db

The database and associated code. Contains various seeding and query scripts, as well as the core sqlite3 file.

### /django-frontend

The web application for updating access rules (which roles can access which facilities and doors)

## Running the system

### Frontend
1. In django-frontend, run `python -m venv .venv` to create a virtual environment
2. In django-frontend, run `source .venv/bin/activate` to enter the virtual environment
3. Run `pip install -r requirements.txt`
4. In **db**, run `sqlite3 cardoor.sqlite3` to access the database
5. In the sqlite3 CLI, run `.read seed.sql` to populate sample data
6. Run `python manage.py runserver` to run the web app. The server is listening on port 8000
7. To create an account (necessary to access application), run `python manage.py createsuperuser` and follow the prompts
