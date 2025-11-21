watch-in-local:
    cargo watch -x run

create-db-docker:
    docker run --name realworld-db \
        -e POSTGRES_PASSWORD=realworld123 \
        -e POSTGRES_USER=realworld \
        -e POSTGRES_DB=realworld_drs \
        -p 5432:5432 \
        -d postgres:15

start-db-docker:
    # Check if the image exists and start it if it does
    docker inspect realworld-db > /dev/null 2>&1 && \
    docker start realworld-db && \
    sqlx migrate run

# justfile