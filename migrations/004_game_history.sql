CREATE TABLE game_history (
    game_id TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
    revision INTEGER NOT NULL,
    decision TEXT NOT NULL,
    PRIMARY KEY (game_id, revision)
);
