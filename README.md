# Noteworx: A Markdown Note-Taking Web App

This is a starter project for a web application written in Rust that allows you to take notes using Markdown syntax and link between them.

## Tech Stack

*   **Backend:** Rust with `axum` web framework.
*   **Database:** PostgreSQL, accessed with `sqlx`.
*   **Frontend:** Server-side rendered HTML with `askama` templates. No JavaScript.
*   **Containerization:** Podman and `podman-compose`.

## Prerequisites

Before you begin, ensure you have the following installed:
*   [Podman](https://podman.io/getting-started/installation)
*   [podman-compose](https://github.com/containers/podman-compose)

## How to Run Locally

### 1. Create the Environment File

Create a file named `.env` in the project root (`noteworx/.env`):

```env
# .env

# PostgreSQL connection details
POSTGRES_USER=noteworx_user
POSTGRES_PASSWORD=your_secret_password
POSTGRES_DB=noteworx_db

# Full database connection URL for the application
# IMPORTANT: The hostname is 'db' for inter-container communication
DATABASE_URL=postgres://noteworx_user:your_secret_password@db:5432/noteworx_db
```

### 2. Run Database Migrations & Generate SQLx Cache

This project uses a self-contained Podman service to prepare the necessary `sqlx` query cache. This command will start the database, wait for it to be ready, and then run the `cargo sqlx prepare` command inside a temporary container.

Run this from the `noteworx` directory:

```bash
podman-compose run --rm sqlx-prepare
```
This will create a `.sqlx` directory in your project. This is required for the application to build. You only need to re-run this command if you add or change SQL queries in the Rust code.

### 3. Build and Start the Application

Now you can build the main application container and start all services.

```bash
podman-compose up --build -d
```
*   `--build`: Builds the image for our `app` service using the `Containerfile`.
*   `-d`: Runs the containers in detached mode.

### 4. Access the Application

Once the containers are running, access the app in your browser at:

**[http://localhost:3000](http://localhost:3000)**

---

## Development Workflow

*   **Making Code Changes:** If you modify Rust source code (`.rs` files) that **does not** change SQL queries, you only need to rebuild and restart:
    ```bash
    podman-compose up --build -d
    ```
*   **Changing SQL Queries:** If you add or modify any SQL queries (e.g., in `src/db.rs`), you must first regenerate the `sqlx` cache before rebuilding:
    ```bash
    podman-compose run --rm sqlx-prepare
    podman-compose up --build -d
    ```
*   **Viewing Logs:**
    ```bash
    podman-compose logs -f app
    ```
*   **Stopping the Services:**
    ```bash
    podman-compose down
    ```

## Viewing the Prepared SQL Data

To see the JSON data that `sqlx` generates for its compile-time checks (including the raw SQL queries), you can run the `data-dump` service:

```bash
podman-compose run --rm data-dump
```
