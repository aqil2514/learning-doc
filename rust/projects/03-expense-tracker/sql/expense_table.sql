CREATE TABLE IF NOT EXISTS expense(
    id INTEGER PRIMARY KEY,
    amount_cents INTEGER NOT NULL,
    category TEXT NOT NULL,
    date TEXT NOT NULL,
    note TEXT
)