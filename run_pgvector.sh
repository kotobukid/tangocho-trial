#!/bin/bash

# .env ファイルを読み込む (カレントディレクトリ、または親ディレクトリ)
if [ -f .env ]; then
    export $(grep -v '^#' .env | xargs)
elif [ -f ../.env ]; then
    export $(grep -v '^#' ../.env | xargs)
fi

CONTAINER_NAME="postgres-pgvector"
IMAGE="docker.io/pgvector/pgvector:pg16"

# 既存の同名コンテナがあれば削除
if podman ps -a --format "{{.Names}}" | grep -q "^${CONTAINER_NAME}$"; then
    echo "Stopping and removing existing container: ${CONTAINER_NAME}..."
    podman rm -f ${CONTAINER_NAME}
fi

echo "Starting ${CONTAINER_NAME} with pgvector..."

# コンテナ起動
podman run --name ${CONTAINER_NAME} \
  -e POSTGRES_USER=${POSTGRES_USER:-postgres} \
  -e POSTGRES_PASSWORD=${POSTGRES_PASSWORD:-postgres} \
  -e POSTGRES_DB=${POSTGRES_DB:-tangocho} \
  -p 5432:5432 \
  -dt ${IMAGE}

echo "Done. You can check logs with: podman logs -f ${CONTAINER_NAME}"
