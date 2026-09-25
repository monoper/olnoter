# Multi-stage Dockerfile for Rust/React development environment
FROM node:22-alpine AS node-builder

WORKDIR /app/frontend
COPY frontend/package*.json ./
RUN npm ci

# Main development image with Rust and Node.js
FROM rust:latest

# Install system dependencies and Node.js
RUN apt-get update && apt-get install -y \
    curl \
    git \
    build-essential \
    pkg-config \
    libssl-dev \
    && curl -fsSL https://deb.nodesource.com/setup_22.x | bash - \
    && apt-get install -y nodejs \
    && rm -rf /var/lib/apt/lists/*

# Install Rust development tools and verify installation
RUN rustup component add rustfmt clippy && \
    cargo install cargo-watch cargo-edit && \
    rustup --version && \
    cargo --version && \
    rustc --version

RUN cargo install sqlx_cli
# Set working directory
WORKDIR /workspaces

# Copy Rust project files
COPY backend ./backend

# Build Rust dependencies (cache layer)
WORKDIR /workspaces/backend
RUN cargo build --release 2>/dev/null || true
WORKDIR /workspaces

# Copy Node.js dependencies from builder
COPY --from=node-builder /app/frontend/node_modules ./frontend/node_modules
COPY frontend ./frontend

# Set environment variables
ENV RUST_BACKTRACE=1
ENV NODE_ENV=development

# Expose ports
EXPOSE 8000 3000 5432

# Default command
CMD ["/bin/bash"]
