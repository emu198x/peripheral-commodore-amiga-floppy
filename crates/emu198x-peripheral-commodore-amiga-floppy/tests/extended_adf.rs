//! An extended ADF in the drive.
//!
//! The images are built here from the layout UAE's `disk.c` describes: a
//! `UAE-1ADF` header, a table entry per track (type, bytes stored, length in
//! bits), then the tracks. The disk turns once in 200 ms whatever is on it,
//! as the *Amiga Hardware Reference Manual* says of the index pulse, so a
//! track's length sets how fast its cells pass.

use emu198x_peripheral_commodore_amiga_floppy::mfm::{MFM_TRACK_BYTES, encode_mfm_track};
use emu198x_peripheral_commodore_amiga_floppy::{
    Adf, AdfError, AmigaFloppyDrive, DD, index_pulse_ticks,
};

const PAL_E_CLOCK_HZ: u64 = 709_379;
const SECTORS: usize = 11 * 512;

fn extended_adf(tracks: &[(u16, u32, &[u8])]) -> Vec<u8> {
    let mut out = b"UAE-1ADF\0\0".to_vec();
    out.extend((tracks.len() as u16).to_be_bytes());
    for (kind, bits, data) in tracks {
        out.extend([0, 0]);
        out.extend(kind.to_be_bytes());
        out.extend((data.len() as u32).to_be_bytes());
        out.extend(bits.to_be_bytes());
    }
    for (_, _, data) in tracks {
        out.extend(*data);
    }
    out
}

/// Sectors on track 0, a long raw track on track 1, nothing on track 2.
fn mixed_disk(sectors: &[u8], raw: &[u8], cells: u32) -> Adf {
    let bytes = extended_adf(&[(0, 0, sectors), (1, cells, raw), (1, 0, &[])]);
    Adf::from_bytes(bytes).expect("a sound extended ADF")
}

fn spin_up(drive: &mut AmigaFloppyDrive, upper: bool) {
    drive.update_control(false, false, upper, true, true);
    while !drive.motor_spinning() {
        drive.tick(PAL_E_CLOCK_HZ);
    }
}

#[test]
fn each_track_reaches_the_head_as_the_image_holds_it() {
    let sectors: Vec<u8> = (0..SECTORS).map(|i| (i * 7) as u8).collect();
    let raw: Vec<u8> = (0..13_200).map(|i| (i * 13) as u8).collect();
    let mut drive = AmigaFloppyDrive::new();
    drive.insert_disk(mixed_disk(&sectors, &raw, 105_595));

    // Head 0: sectors, encoded as an ordinary ADF's are.
    spin_up(&mut drive, false);
    assert_eq!(drive.raw_track_cells(), None);
    assert_eq!(
        drive.encode_mfm_track(),
        Some(encode_mfm_track(&sectors, 0, 11))
    );

    // Head 1: the stored bits, with their own length.
    drive.update_control(false, false, true, true, true);
    assert_eq!(drive.raw_track_cells(), Some(105_595));
    assert_eq!(drive.encode_mfm_track(), Some(raw));

    // Cylinder 1 was not recorded, so the head reads noise.
    drive.update_control(true, true, false, true, true);
    assert_eq!(drive.raw_track_cells(), None);
    let noise = drive.encode_mfm_track().expect("a disk is present");
    assert_eq!(noise.len(), MFM_TRACK_BYTES);
}

#[test]
fn the_older_forms_sync_word_goes_back_in_front_of_its_track() {
    let mut bytes = b"UAE--ADF".to_vec();
    bytes.extend([0xA2, 0x45, 0, 6]);
    bytes.extend([0; 159 * 4]);
    bytes.extend([1, 2, 3, 4, 5, 6]);
    let mut drive = AmigaFloppyDrive::new();
    drive.insert_disk(Adf::from_bytes(bytes).expect("a sound image"));
    assert_eq!(drive.raw_track_cells(), Some(64));
    assert_eq!(
        drive.encode_mfm_track(),
        Some(vec![0xA2, 0x45, 1, 2, 3, 4, 5, 6])
    );
}

#[test]
fn a_track_of_any_length_passes_in_one_revolution() {
    let mut drive = AmigaFloppyDrive::new();
    drive.insert_disk(mixed_disk(&[0; SECTORS], &[0x92; 13_200], 105_600));
    spin_up(&mut drive, true);
    let cells = drive.raw_track_cells().expect("a raw track");
    let ticks = index_pulse_ticks(PAL_E_CLOCK_HZ);

    assert_eq!(drive.position_in(cells, PAL_E_CLOCK_HZ), 0);
    for tick in 1..ticks {
        assert!(!drive.tick(PAL_E_CLOCK_HZ), "early index at {tick}");
        let expected = tick * u64::from(cells) / ticks;
        assert_eq!(
            u64::from(drive.position_in(cells, PAL_E_CLOCK_HZ)),
            expected
        );
    }
    assert!(drive.tick(PAL_E_CLOCK_HZ), "one index pulse a revolution");
    assert_eq!(drive.position_in(cells, PAL_E_CLOCK_HZ), 0);
}

#[test]
fn an_extended_adf_is_always_write_protected() {
    let sectors = vec![0x11; SECTORS];
    let disk = mixed_disk(&sectors, &[0x92; 13_200], 105_600);
    let original = disk.bytes().to_vec();
    let mut drive = AmigaFloppyDrive::new();
    // Even when the host allows writes.
    drive.insert_disk_writable(disk, true);
    assert!(drive.status().write_protect);
    assert_eq!(drive.diagnostic_snapshot().disk_writable, Some(false));

    // A program can still try. Nothing changes.
    for pair in encode_mfm_track(&[0xEE; SECTORS], 0, 11).as_chunks::<2>().0 {
        drive.note_write_mfm_word(u16::from_be_bytes(*pair));
    }
    assert_eq!(drive.flush_write_capture(), 0);
    assert_eq!(drive.save_adf(), Some(original));
}

#[test]
fn an_ordinary_adf_has_no_raw_tracks() {
    let mut drive = AmigaFloppyDrive::new();
    drive.insert_disk(Adf::from_bytes(vec![0; DD.len()]).expect("a blank ADF"));
    assert!(!drive.may_have_raw_tracks());
    assert_eq!(drive.raw_track_cells(), None);
    assert!(!drive.status().write_protect);
}

#[test]
fn a_faulty_image_is_refused_with_its_reason() {
    let mut cut = extended_adf(&[(1, 32, &[0; 4])]);
    cut.pop();
    assert!(matches!(
        Adf::from_bytes(cut),
        Err(AdfError::CorruptExtendedAdf { track: Some(0), .. })
    ));
    assert!(matches!(
        Adf::from_bytes(extended_adf(&[(7, 32, &[0; 4])])),
        Err(AdfError::UnsupportedExtendedAdf { track: Some(0), .. })
    ));
}
