FROM postgres:18

RUN apt-get update && apt-get install -y \
    wget \
    unzip
# Pick the package matching the build platform: arm64 on Apple Silicon, amd64 on CI.
RUN arch="$(dpkg --print-architecture)" \
    && wget "https://github.com/timescale/pg_textsearch/releases/download/v1.4.0/pg-textsearch-v1.4.0-pg18-${arch}.zip" \
    && unzip "pg-textsearch-v1.4.0-pg18-${arch}.zip" \
    && apt-get install -y "./pg-textsearch-postgresql-18_1.4.0-1_${arch}.deb"
RUN apt-get install -y postgresql-18-pgvector

EXPOSE 5432