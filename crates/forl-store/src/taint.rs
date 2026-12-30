//! What must never stand in a record or a blob: secrets (INV-STORE-03), and in an identity the time on the wall or a
//! runtime's trace (INV-STORE-04; §62.7). One scan reads bytes before they are written, one lint reads the names of
//! the fields that this store's own records have.

use crate::{
    MIGRATION_SCHEMA, SWEEP_SCHEMA, VINTAGE_SCHEMA,
    cut::{CUT, EVENT},
    mmr::{CHECKPOINT_DOMAIN, SEGMENT_HEADER_DOMAIN},
    record::LOG_DOMAIN,
};

/// INV-STORE-03: whether `bytes` hold a private key in PEM armour of any kind, or a marker of FORL's own secrets.
#[must_use]
pub fn contains_secret_marker(bytes: &[u8]) -> bool {
    const ARMOUR: &[u8] = b"-----BEGIN ";
    bytes.iter().enumerate().any(|(i, byte)| match byte {
        b'-' => bytes[i..].strip_prefix(ARMOUR).is_some_and(|rest| {
            // RSA, EC, OPENSSH, ENCRYPTED and PGP all end in the same two words, and no label is longer than this.
            let label = &rest[..rest.len().min(48)];
            let end = label.windows(5).position(|part| part == b"-----");
            label[..end.unwrap_or(label.len())]
                .windows(11)
                .any(|part| part == b"PRIVATE KEY")
        }),
        b'f' => bytes[i..].starts_with(b"forl.secret."),
        _ => false,
    })
}

/// How a field is written.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FieldKind {
    U32,
    U64,
    Digest,
    Text,
    Bytes,
}

/// One kind of record of this store: the fields in the order in which its codec writes them.
#[derive(Clone, Copy, Debug)]
pub struct RecordSchema {
    pub id: &'static str,
    /// Which record of the schema, where it has several.
    pub variant: &'static str,
    pub fields: &'static [(&'static str, FieldKind)],
}

use FieldKind::{Bytes, Digest, Text, U32, U64};

/// Every record that this store writes, each in its fullest form. `bd_034_1` holds each row to what the codec writes.
pub const RECORD_SCHEMAS: &[RecordSchema] = &[
    RecordSchema {
        id: LOG_DOMAIN,
        variant: "data",
        fields: &[
            ("seq", U64),
            ("prev", Digest),
            ("entry", Bytes),
            ("schema", Text),
            ("stamp", Bytes),
            ("rights", Bytes),
            ("corrects", U64),
            ("body_form", Bytes),
            ("body_digest", Digest),
            ("body_len", U64),
        ],
    },
    RecordSchema {
        id: LOG_DOMAIN,
        variant: "inline data",
        fields: &[
            ("seq", U64),
            ("prev", Digest),
            ("entry", Bytes),
            ("schema", Text),
            ("stamp", Bytes),
            ("rights", Bytes),
            ("corrects", U64),
            ("body_form", Bytes),
            ("body", Bytes),
        ],
    },
    RecordSchema {
        id: LOG_DOMAIN,
        variant: "recovered tail",
        fields: &[
            ("seq", U64),
            ("prev", Digest),
            ("entry", Bytes),
            ("discarded_bytes", U64),
        ],
    },
    RecordSchema {
        id: VINTAGE_SCHEMA,
        variant: "",
        fields: &[
            ("source", Text),
            ("vintage", Text),
            ("payload_digest", Digest),
            ("payload_len", U64),
        ],
    },
    RecordSchema {
        id: MIGRATION_SCHEMA,
        variant: "migrate",
        fields: &[
            ("event", Text),
            ("domain", Text),
            ("version", U32),
            ("layout", Digest),
            ("migration_digest", Digest),
            ("migration_len", U64),
        ],
    },
    RecordSchema {
        id: MIGRATION_SCHEMA,
        variant: "freeze",
        fields: &[
            ("event", Text),
            ("domain", Text),
            ("version", U32),
            ("rulings", U32),
            ("ruling", Text),
            ("adr", Text),
            ("ruling", Text),
            ("adr", Text),
        ],
    },
    RecordSchema {
        id: SWEEP_SCHEMA,
        variant: "",
        fields: &[("files", U64), ("bytes", U64), ("unreferenced", U64)],
    },
    RecordSchema {
        id: EVENT,
        variant: "effect",
        fields: &[
            ("log", Text),
            ("operation", Digest),
            ("role", Bytes),
            ("authorization_log", Text),
            ("authorization_seq", U64),
            ("authorization_head", Digest),
            ("reservation_log", Text),
            ("reservation_seq", U64),
            ("reservation_head", Digest),
            ("token_spend_log", Text),
            ("token_spend_seq", U64),
            ("token_spend_head", Digest),
            ("schema", Text),
            ("payload", Bytes),
        ],
    },
    RecordSchema {
        id: CUT,
        variant: "",
        fields: &[("heads", Bytes), ("closure", Digest)],
    },
    RecordSchema {
        id: CHECKPOINT_DOMAIN,
        variant: "",
        fields: &[
            ("domain", Text),
            ("seq", U64),
            ("head", Digest),
            ("mmr_root", Digest),
            ("projection", Digest),
            ("signature", Text),
        ],
    },
    RecordSchema {
        id: SEGMENT_HEADER_DOMAIN,
        variant: "",
        fields: &[
            ("domain", Text),
            ("segment", U32),
            ("first_seq", U64),
            ("prev_last", Digest),
            ("codec", U32),
        ],
    },
];

/// The first field of `schema` that an invariant forbids, with the invariant. A name is read word by word, so
/// `seed_root` and `signing_key` are found, and `token_spend_seq`, the record of a token's use, is not.
#[must_use]
pub fn forbidden_field(schema: &RecordSchema) -> Option<(&'static str, &'static str)> {
    const SECRET: &[&str] = &[
        "secret",
        "seed",
        "key",
        "private",
        "password",
        "passphrase",
        "credential",
        "bearer",
    ];
    const HOST: &[&str] = &[
        "wall",
        "trace",
        "fingerprint",
        "host",
        "hostname",
        "pid",
        "thread",
        "worker",
    ];
    schema.fields.iter().find_map(|(name, _)| {
        let has = |words: &[&str]| name.split('_').any(|word| words.contains(&word));
        if has(SECRET) {
            Some((*name, "INV-STORE-03"))
        } else if has(HOST) {
            Some((*name, "INV-STORE-04"))
        } else {
            None
        }
    })
}
