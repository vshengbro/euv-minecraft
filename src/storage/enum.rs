/// Error variants produced during versioned persistence encoding, decoding, and storage I/O.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StorageError {
    /// Requested key or world identifier does not exist in storage.
    NotFound,
    /// Stored payload failed IEEE CRC32 integrity verification.
    CorruptedChecksum,
    /// Stored payload syntax, bounds, or field count is invalid or truncated.
    MalformedData,
    /// Payload envelope declares an unsupported schema version.
    UnsupportedVersion,
    /// Backing key-value store reported a persistence write failure.
    WriteFailed,
}
