CREATE TABLE months (
 month TEXT PRIMARY KEY, income INTEGER NOT NULL CHECK(income>=0),
 budget INTEGER NOT NULL CHECK(budget>=0)
) STRICT;
CREATE TABLE catalog (
 id INTEGER PRIMARY KEY,
 kind TEXT NOT NULL CHECK(kind IN ('bank','account','card','category','method')),
 name TEXT NOT NULL COLLATE NOCASE CHECK(length(trim(name))>0),
 bank INTEGER REFERENCES catalog(id),
 max_credit INTEGER CHECK(max_credit>0),
 cutoff INTEGER CHECK(cutoff BETWEEN 1 AND 31),
 house INTEGER NOT NULL DEFAULT 0,
 CHECK((kind IN ('card','account')) = (bank IS NOT NULL)),
 CHECK(kind='card' OR (max_credit IS NULL AND cutoff IS NULL))
) STRICT;
CREATE UNIQUE INDEX catalog_name ON catalog(kind,ifnull(bank,0),name);
CREATE TABLE transactions (
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 month TEXT NOT NULL REFERENCES months(month), date TEXT NOT NULL, name TEXT NOT NULL,
 category INTEGER REFERENCES catalog(id), amount INTEGER NOT NULL CHECK(amount>0),
 method INTEGER REFERENCES catalog(id), source INTEGER REFERENCES catalog(id),
 paid INTEGER NOT NULL CHECK(paid IN (0,1)), notes TEXT NOT NULL
) STRICT;
CREATE INDEX source_month ON transactions(source,month);
