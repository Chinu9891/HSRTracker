CREATE TABLE pulls (
    id INTEGER NOT NULL PRIMARY KEY,
    item_id TEXT NOT NULL REFERENCES items(id),
    obtained_at TIMESTAMP NOT NULL
);

CREATE TABLE items (
    id TEXT NOT NULL PRIMARY KEY,
    name TEXT NOT NULL,
    rarity INTEGER NOT NULL,
    item_type TEXT NOT NULL CHECK (
        item_type IN ('character', 'lightcone')
    ),
    icon_path TEXT NOT NULL
);

CREATE INDEX idx_pulls_item_id
ON pulls(item_id);

CREATE INDEX idx_pulls_obtained_at
ON pulls(obtained_at);