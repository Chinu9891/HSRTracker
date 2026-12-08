CREATE TABLE current_resource_version (
    id INTEGER PRIMARY KEY DEFAULT 1 CHECK (id = 1) NOT NULL,
    version TEXT NOT NULL,
    timestamp BIGINT NOT NULL
);