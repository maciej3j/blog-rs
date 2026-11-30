-- Add migration script here
CREATE TABLE users(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    usernameVARCHAR(64) NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE TABLE posts(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    titleVARCHAR(255) NOT NULL,
    slugVARCHAR(255) NOT NULL UNIQUE,
    summary TEXT NOT NULL,
    content_md TEXT NOT NULL,
    content_html TEXT NOT NULL,
    published BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_posts_published_created
ON posts(published,
created_at DESC);
