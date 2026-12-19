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
    && npm install -g pnpm \
    && rm -rf /var/lib/apt/lists/*

# Install Rust development tools and verify installation
RUN rustup component add rustfmt clippy && \
    cargo install cargo-watch cargo-edit && \
    rustup --version && \
    cargo --version && \
    rustc --version

RUN cargo install sqlx-cli
# Set working directory
WORKDIR /workspaces
RUN curl -fsSL https://claude.ai/install.sh | bash && \
    echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc

# Copy Rust project files
COPY backend ./backend

# Build Rust dependencies (cache layer)
WORKDIR /workspaces/backend
RUN cargo build --release 2>/dev/null || true
WORKDIR /workspaces

# Set environment variables
ENV RUST_BACKTRACE=1
ENV NODE_ENV=development

# Expose ports
EXPOSE 5173 3000 5432

# Default command
CMD ["/bin/bash"]
