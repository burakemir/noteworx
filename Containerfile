# Two-stage build for a small final image
# 1. Builder stage
FROM rust:1-bullseye as builder

# Install sqlx-cli for migrations (can be cached)
RUN cargo install sqlx-cli
WORKDIR /usr/src/noteworx

# --- Caching Dependencies ---
# Copy only the dependency manifests
COPY Cargo.toml Cargo.lock ./

# Create a dummy project to build and cache only the dependencies.
# This layer is only rebuilt if Cargo.toml or Cargo.lock change.
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release

# --- Building the Application ---
# Now copy all application assets. This ensures that if a template or stylesheet
# changes, the build cache is correctly invalidated.
COPY src ./src
COPY .sqlx ./.sqlx
COPY templates ./templates
COPY static ./static
COPY migrations ./migrations

# Build the real application. This will be much faster as all dependencies
# are already cached from the step above.
RUN rm -f target/release/deps/noteworx* # Clean up dummy build artifacts
RUN SQLX_OFFLINE=true cargo install --path .

# 2. Runtime stage
FROM debian:bullseye-slim

# Copy the compiled binary and static assets from the builder stage
COPY --from=builder /usr/local/cargo/bin/noteworx /usr/local/bin/noteworx
COPY ./static /usr/local/bin/static
COPY ./templates /usr/local/bin/templates

# Set the working directory so the app can find the assets
WORKDIR /usr/local/bin

# Expose the port the app runs on
EXPOSE 3000

# Set the entrypoint
CMD ["noteworx"]
