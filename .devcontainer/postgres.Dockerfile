FROM postgres:18

RUN apt-get update && apt-get install -y \
    wget \
    unzip
RUN wget https://github.com/timescale/pg_textsearch/releases/download/v1.4.0/pg-textsearch-v1.4.0-pg18-arm64.zip
RUN unzip pg-textsearch-v1.4.0-pg18-arm64.zip
RUN apt-get install ./pg-textsearch-postgresql-18_1.4.0-1_arm64.deb
RUN apt-get install postgresql-18-pgvector

EXPOSE 5432