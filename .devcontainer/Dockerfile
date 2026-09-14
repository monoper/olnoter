# Multi-stage Dockerfile for Python/React development environment
FROM node:22-alpine AS node-builder

WORKDIR /app/frontend
COPY frontend/package*.json ./
RUN npm ci

# Main development image with both Python and Node.js
FROM python:3.14-slim

# Install Node.js and npm
RUN apt-get update && apt-get install -y \
    curl \
    git \
    build-essential \
    && curl -fsSL https://deb.nodesource.com/setup_22.x | bash - \
    && apt-get install -y nodejs \
    && rm -rf /var/lib/apt/lists/*
RUN curl -LsSf https://astral.sh/uv/install.sh | sh
# Set working directory
WORKDIR /workspaces

# Copy Python project files
COPY pyproject.toml pyproject.lock* ./
COPY backend ./backend

# Install Python dependencies
RUN pip install --no-cache-dir -e .

# Copy Node.js dependencies from builder
COPY --from=node-builder /app/frontend/node_modules ./frontend/node_modules
COPY frontend ./frontend

# Install additional development tools
RUN pip install --no-cache-dir \
    ipython \
    pytest \
    pytest-asyncio \
    black \
    ruff \
    mypy

# Set environment variables
ENV PYTHONUNBUFFERED=1
ENV NODE_ENV=development

# Expose ports
EXPOSE 8000 3000 5432

# Default command
CMD ["/bin/bash"]
