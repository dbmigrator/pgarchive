//! Tests using dumps of the same database made by different pg_dump versions
//! and with different compression methods.
use pgarchive::{Archive, ArchiveError, CompressionMethod, Section};
use std::fs::File;
use std::io::Read;
use std::path::Path;

const PIZZA_DATA: &str =
    "1\tThe Classic\n2\tAll Cheese\n3\tVeggie\n4\tThe Everything\n5\tVegan\n\\.\n\n\n";

fn open(name: &str) -> Result<(File, Archive), ArchiveError> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(name);
    let mut f = File::open(path)?;
    let archive = Archive::parse(&mut f)?;
    Ok((f, archive))
}

fn read_pizza(f: &mut File, archive: &Archive) -> Result<String, ArchiveError> {
    let entry = archive
        .find_toc_entry(Section::Data, "TABLE DATA", "pizza")
        .expect("no data for pizza table present");
    let mut data = String::new();
    archive.read_data(f, entry)?.read_to_string(&mut data)?;
    Ok(data)
}

#[test]
fn pg14_explicit_gzip_level() -> Result<(), ArchiveError> {
    let (mut f, archive) = open("pg14-gzip6.pgdump")?;
    assert_eq!(archive.version, (1, 14, 0));
    assert_eq!(archive.compression_method, CompressionMethod::Gzip(6));
    assert_eq!(read_pizza(&mut f, &archive)?, PIZZA_DATA);
    Ok(())
}

#[test]
fn pg18_gzip() -> Result<(), ArchiveError> {
    let (mut f, archive) = open("pg18-gzip.pgdump")?;
    assert_eq!(archive.version, (1, 16, 0));
    assert_eq!(archive.compression_method, CompressionMethod::Gzip(0));
    assert_eq!(read_pizza(&mut f, &archive)?, PIZZA_DATA);
    Ok(())
}

#[test]
fn pg18_uncompressed() -> Result<(), ArchiveError> {
    let (mut f, archive) = open("pg18-none.pgdump")?;
    assert_eq!(archive.compression_method, CompressionMethod::None);
    assert_eq!(read_pizza(&mut f, &archive)?, PIZZA_DATA);
    Ok(())
}

#[test]
fn pg18_unsupported_compression() -> Result<(), ArchiveError> {
    for (name, method) in [
        ("pg18-lz4.pgdump", CompressionMethod::LZ4),
        ("pg18-zstd.pgdump", CompressionMethod::ZSTD),
    ] {
        let (mut f, archive) = open(name)?;
        assert_eq!(archive.compression_method, method);
        match read_pizza(&mut f, &archive) {
            Err(ArchiveError::CompressionMethodNotSupported(m)) => assert_eq!(m, method),
            other => panic!("{}: unexpected result {:?}", name, other),
        }
    }
    Ok(())
}

#[test]
fn pg19_statistics() -> Result<(), ArchiveError> {
    let (mut f, archive) = open("pg19-statistics.pgdump")?;
    assert_eq!(archive.version, (1, 16, 0));
    assert!(archive
        .toc_entries
        .iter()
        .any(|e| e.desc == "STATISTICS DATA" && e.tag == "pizza" && !e.defn.is_empty()));
    assert_eq!(read_pizza(&mut f, &archive)?, PIZZA_DATA);
    Ok(())
}
