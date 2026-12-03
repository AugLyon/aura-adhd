-- How often this child said card `next` right after card `prev`: the learned part of the bigram model (REQ-02).
CREATE TABLE aac_pairs (
    prev  INTEGER NOT NULL,
    next  INTEGER NOT NULL,
    count INTEGER NOT NULL DEFAULT 1,
    PRIMARY KEY (prev, next)
);
