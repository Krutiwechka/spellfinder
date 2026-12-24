default:
    @just --list

dev: 
    cd frontend/spells-web && dx serve
test: 
    cd frontend && cargo test
