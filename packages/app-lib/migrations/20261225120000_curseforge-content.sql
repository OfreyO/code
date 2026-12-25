CREATE TABLE curseforge_files (
    sha1 TEXT PRIMARY KEY NOT NULL,
    mod_id INTEGER NOT NULL,
    file_id INTEGER NOT NULL,
    details TEXT NOT NULL
);

CREATE TABLE curseforge_updates (
    sha1 TEXT NOT NULL REFERENCES curseforge_files(sha1) ON DELETE CASCADE,
    target TEXT NOT NULL,
    file_id INTEGER NOT NULL,
    PRIMARY KEY (sha1, target)
);

CREATE TABLE curseforge_fingerprints (
    sha1 TEXT PRIMARY KEY NOT NULL,
    fingerprint INTEGER NOT NULL
);
