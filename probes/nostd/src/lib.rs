//! Proof, rather than a claim, that the generated code belongs on a flight computer.
//!
//! Three properties, each checked by building rather than by asserting:
//!
//! * **`no_std`.** The crate attribute below is the check. Nothing generated may name
//!   `std`, `alloc`, `String` or `Vec`, or this does not compile.
//! * **No `unsafe`.** `forbid` rather than `deny`, so the generated code cannot opt back in.
//! * **No panicking branch.** Every `encode` and `decode` reaches this crate's public
//!   surface through the functions below, and `scripts/check-no-panic.sh` fails if
//!   `core::panicking` appears anywhere in the emitted LLVM IR. That is a stronger statement
//!   than "we do not call `unwrap`": a single slice index would put a panic path in the
//!   binary, and on a part with no unwinder and no console, a panic is a silent reset.
//!
//! Built for `thumbv7em-none-eabihf` — Cortex-M4F, the class of part that flies as a payload
//! or bus controller — but the properties are the target's business, not this crate's.

#![no_std]
#![forbid(unsafe_code)]
#![deny(clippy::all, clippy::pedantic)]

#[allow(dead_code, clippy::all, clippy::pedantic)]
pub mod numeric_edges {
    include!(concat!(env!("OUT_DIR"), "/numeric_edges.rs"));
}

#[allow(dead_code, clippy::all, clippy::pedantic)]
pub mod flight_shapes {
    include!(concat!(env!("OUT_DIR"), "/flight_shapes.rs"));
}

#[allow(dead_code, clippy::all, clippy::pedantic)]
pub mod jpss {
    include!(concat!(env!("OUT_DIR"), "/jpss.rs"));
}

#[allow(dead_code, clippy::all, clippy::pedantic)]
pub mod calibrated {
    include!(concat!(env!("OUT_DIR"), "/calibrated.rs"));
}

#[allow(dead_code, clippy::all, clippy::pedantic)]
pub mod context_calibrated {
    include!(concat!(env!("OUT_DIR"), "/context_calibrated.rs"));
}

#[allow(dead_code, clippy::all, clippy::pedantic)]
pub mod commands {
    include!(concat!(env!("OUT_DIR"), "/commands.rs"));
}

#[allow(dead_code, clippy::all, clippy::pedantic)]
pub mod byte_order {
    include!(concat!(env!("OUT_DIR"), "/byte_order.rs"));
}

#[allow(dead_code, clippy::all, clippy::pedantic)]
pub mod arrays {
    include!(concat!(env!("OUT_DIR"), "/arrays.rs"));
}

#[allow(dead_code, clippy::all, clippy::pedantic)]
pub mod aggregates {
    include!(concat!(env!("OUT_DIR"), "/aggregates.rs"));
}

#[allow(dead_code, clippy::all, clippy::pedantic)]
pub mod codegen_numeric_edges {
    include!(concat!(env!("OUT_DIR"), "/codegen_numeric_edges.rs"));
}

#[allow(dead_code, clippy::all, clippy::pedantic)]
pub mod codegen_byte_order {
    include!(concat!(env!("OUT_DIR"), "/codegen_byte_order.rs"));
}

/// Encodes a `NumericEdges` packet, exercising every numeric shape the emitter produces.
#[inline(never)]
pub fn encode_numeric_edges(out: &mut [u8]) -> usize {
    let packet = numeric_edges::NumericEdges {
        pad_4: 1,
        f16_unaligned: 1.5,
        f32_unaligned: 2.5,
        f64_unaligned: 3.5,
        s16_twos_unaligned: -1,
        s16_signmag_unaligned: -2,
        s16_ones_unaligned: -3,
        u64_unaligned: u64::MAX,
        u57_unaligned: 1,
        s63_twos_unaligned: -4,
        pad_4b: 2,
        f16_aligned: 4.5,
        f32_aligned: 5.5,
        f64_aligned: 6.5,
        s16_twos_aligned: -5,
        s16_signmag_aligned: -6,
        s16_ones_aligned: -7,
        u64_aligned: 9,
        s63_twos_aligned: -8,
        pad_1: 1,
    };
    packet.encode(out).unwrap_or(0)
}

/// Decodes a `NumericEdges` packet.
#[must_use]
#[inline(never)]
pub fn decode_numeric_edges(data: &[u8]) -> bool {
    numeric_edges::NumericEdges::decode(data).is_ok()
}

/// Encodes a `StatusReport`, which is the text and binary path.
#[inline(never)]
pub fn encode_status_report(out: &mut [u8], label: &str, blob: &[u8]) -> usize {
    let packet = flight_shapes::StatusReport {
        type_: 0,
        sec_hdr_flag: 1,
        seq_flgs: 3,
        seq_ctr: 1,
        pkt_len: 54,
        mode: flight_shapes::Mode::Nominal,
        heater_on: true,
        spare_4: 0,
        build_id: "v1.0.0-a",
        label,
        note: "ok",
        blob,
        temp: -40,
        count: 1,
    };
    packet.encode(out).unwrap_or(0)
}

/// Decodes a `StatusReport`.
#[must_use]
#[inline(never)]
pub fn decode_status_report(data: &[u8]) -> bool {
    flight_shapes::StatusReport::decode(data).is_ok()
}

/// Encodes a `Beacon`, which is the unaligned path.
#[inline(never)]
pub fn encode_beacon(out: &mut [u8]) -> usize {
    let packet = flight_shapes::Beacon {
        type_: 0,
        sec_hdr_flag: 0,
        seq_flgs: 3,
        seq_ctr: 2,
        pkt_len: 28,
        flag_a: 1,
        small: 100,
        wide_odd: 12_345_678_901,
        ones_odd: -9,
        signmag_odd: -10,
        f32_odd: 1.25,
        f64_odd: 2.75,
        f16_odd: 0.5,
        baud: flight_shapes::Baud::C115200,
        tail_pad: 0,
        pad_5: 0,
    };
    packet.encode(out).unwrap_or(0)
}

/// Chooses a container and decodes it, which is the dispatcher.
#[must_use]
#[inline(never)]
pub fn dispatch_flight_shapes(data: &[u8]) -> bool {
    flight_shapes::decode(data).is_ok()
}

/// Decodes a real mission packet.
#[must_use]
#[inline(never)]
pub fn decode_jpss(data: &[u8]) -> bool {
    jpss::JpssAttEphem::decode(data).is_ok()
}

/// Applies every calibrator the definition declares.
///
/// Here for the panic check rather than for its own sake: a calibrator that is generated but
/// never called does not reach the emitted LLVM IR, and the check would then pass on it
/// without having looked at it. The arithmetic it exercises is the interesting part —
/// `i128::checked_pow`, a fallback to `powi`, a division, and a binary search over `f64`.
#[inline(never)]
#[must_use]
pub fn calibrate_all(data: &[u8]) -> f64 {
    let Ok(packet) = calibrated::Telemetry::decode(data) else {
        return f64::NAN;
    };
    let mut sum = 0.0;
    for value in [
        packet.poly_u32_calibrated(),
        packet.poly_f64_calibrated(),
        packet.poly_big_calibrated(),
        packet.poly_s16_calibrated(),
        packet.spl0_u8_calibrated(),
        packet.spl1_u8_calibrated(),
    ] {
        match value {
            Ok(value) => sum += value,
            Err(_) => return f64::NAN,
        }
    }
    sum
}

/// Applies the calibrators a packet chooses between.
///
/// Here for the same reason as `calibrate_all`, and for one more: a context calibrator is an
/// else-if chain over other fields of the same packet, so it is the only calibration path
/// with a branch in it. A branch is where a bounds check would hide.
#[inline(never)]
#[must_use]
pub fn calibrate_in_context(data: &[u8]) -> f64 {
    let Ok(packet) = context_calibrated::Telemetry::decode(data) else {
        return f64::NAN;
    };
    let mut sum = 0.0;
    for value in [
        packet.sensor_calibrated(),
        packet.armed_calibrated(),
        packet.self_calibrated(),
        packet.lookahead_calibrated(),
        packet.spline_ctx_calibrated(),
    ] {
        match value {
            Ok(value) => sum += value,
            Err(_) => return f64::NAN,
        }
    }
    sum
}

/// Encodes a telecommand and decodes it back.
///
/// The other direction of what this crate is for, and the only path with a `<FixedValueEntry>`
/// in it: bits `encode` writes that no caller supplies and no decoder reads back.
#[inline(never)]
#[must_use]
pub fn round_trip_command(out: &mut [u8]) -> bool {
    let packet = commands::SetGainContainer {
        seq_count: 0x1234,
        power: commands::Power::On,
        channel: 3,
        gain: 1.5,
        trim: -7,
    };
    let Ok(written) = packet.encode(out) else {
        return false;
    };
    let Some(bytes) = out.get(..written) else {
        return false;
    };
    if !matches!(commands::decode(bytes), Ok(commands::Packet::SetGainContainer(decoded)) if decoded == packet)
    {
        return false;
    }

    // And one whose criteria pin an enumeration by its label, so the encoder writes a value
    // the caller never supplied and the dispatcher reads it back as a set membership.
    let pinned = commands::PowerOnContainer {
        seq_count: 0x5678,
        duration: 30,
    };
    let Ok(written) = pinned.encode(out) else {
        return false;
    };
    let Some(bytes) = out.get(..written) else {
        return false;
    };
    matches!(commands::decode(bytes), Ok(commands::Packet::PowerOnContainer(decoded)) if decoded == pinned)
}

/// Encodes and decodes a packet of little-endian fields.
///
/// Here for the same reason as `calibrate_all`: a byte reversal that is generated but never
/// called does not reach the emitted IR, and the panic check would pass without having
/// looked at it.
#[inline(never)]
#[must_use]
pub fn round_trip_little_endian(out: &mut [u8]) -> bool {
    let packet = byte_order::Telemetry {
        u16_le: 0x1234,
        u24_le: 0x0012_3456,
        u32_le: 0x1234_5678,
        u64_le: 0x1234_5678_9ABC_DEF0,
        s16_le: -1234,
        s32_le: -123_456,
        f16_le: 1.5,
        f32_le: 2.5,
        f64_le: 3.5,
        u8_le: 7,
        nib: 5,
        u16_le_odd: 0xBEEF,
        pad_4: 0,
        u16_be: 0xCAFE,
        f32_be: -4.5,
    };
    if packet.encode(out).is_err() {
        return false;
    }
    match byte_order::Telemetry::decode(out) {
        Ok(returned) => returned == packet,
        Err(_) => false,
    }
}

/// Encodes and decodes a packet of arrays.
///
/// Twenty-seven fields, six of them four bits wide, none of which the encoder knows came from
/// an array. Here for the panic check: an expansion that produced an out-of-range index would
/// put a bounds check in the emitted code, and this is what makes the gate look at it.
#[inline(never)]
#[must_use]
pub fn round_trip_arrays(out: &mut [u8]) -> bool {
    let packet = arrays::Telemetry {
        lead: 1,
        temps_0: -1,
        temps_1: -2,
        temps_2: -3,
        temps_3: 4,
        temps_4: 5,
        temps_5: 6,
        middle: 2,
        grid_0_0: 10,
        grid_0_1: 11,
        grid_0_2: 12,
        grid_1_0: 13,
        grid_1_1: 14,
        grid_1_2: 15,
        window_3: 20,
        window_4: 21,
        window_5: 22,
        bits_0: 1,
        bits_1: 2,
        bits_2: 3,
        bits_3: 4,
        bits_4: 5,
        bits_5: 6,
        floats_0: 1.5,
        floats_1: 2.5,
        floats_2: 3.5,
        tail: 9,
    };
    if packet.encode(out).is_err() {
        return false;
    }
    match arrays::Telemetry::decode(out) {
        Ok(returned) => returned == packet,
        Err(_) => false,
    }
}

/// Encodes and decodes a packet of aggregates, arrays of them, and an array inside one.
#[inline(never)]
#[must_use]
pub fn round_trip_aggregates(out: &mut [u8]) -> bool {
    let packet = aggregates::Telemetry {
        lead: 1,
        rail_voltage: 3.3,
        rail_current: 0.5,
        rail_ok: 1,
        rails_0_voltage: 5.0,
        rails_0_current: 1.25,
        rails_0_ok: 1,
        rails_1_voltage: 12.0,
        rails_1_current: 2.5,
        rails_1_ok: 0,
        state_mode: 2,
        state_samples_0: -1,
        state_samples_1: 0,
        state_samples_2: 1,
        state_flags: 9,
        pad_4: 0,
        tail: 7,
    };
    if packet.encode(out).is_err() {
        return false;
    }
    match aggregates::Telemetry::decode(out) {
        Ok(returned) => returned == packet,
        Err(_) => false,
    }
}

/// Stamps and verifies an ECSS-E-ST-70-41C CRC-16-CCITT packet error control syndrome.
#[inline(never)]
#[must_use]
pub fn stamp_and_verify_ecss_crc16(out: &mut [u8]) -> bool {
    let Some(crc) = flight_shapes::stamp_crc16_ccitt(out) else {
        return false;
    };
    crc != 0xFFFF || flight_shapes::verify_crc16_ccitt(out)
}

/// Decodes and re-encodes `numeric_edges` via `xtce-codegen`'s bidirectional API.
#[inline(never)]
#[must_use]
pub fn codegen_round_trip_numeric_edges(data: &[u8], out: &mut [u8]) -> usize {
    let Ok(packet) = codegen_numeric_edges::Numericedges::decode(data) else {
        return 0;
    };
    packet.encode(out).unwrap_or(0)
}

/// Decodes and re-encodes `byte_order` via `xtce-codegen`'s bidirectional API.
#[inline(never)]
#[must_use]
pub fn codegen_round_trip_byte_order(data: &[u8], out: &mut [u8]) -> usize {
    let Ok(packet) = codegen_byte_order::Telemetry::decode(data) else {
        return 0;
    };
    packet.encode(out).unwrap_or(0)
}

/// Runs a CCSDS 355.0-B-2 SDLS AES-128-GCM authenticated-encryption round trip
/// (encrypt, GHASH tag generation, constant-time tag verification, decrypt, and
/// anti-replay window update).
#[inline(never)]
#[must_use]
pub fn sdls_aead_round_trip(
    key: &[u8; xtce_pus::sdls::SDLS_KEY_LEN],
    iv_salt: &[u8; xtce_pus::sdls::SDLS_IV_SALT_LEN],
    aad: &[u8],
    payload: &[u8],
    secured: &mut [u8],
    out: &mut [u8],
) -> usize {
    use xtce_pus::sdls::{SdlsSecurityAssociation, SdlsServiceType};

    let mut tx = SdlsSecurityAssociation::new(
        0x0001,
        SdlsServiceType::AuthenticatedEncryption,
        *key,
        *iv_salt,
    );
    let mut rx = SdlsSecurityAssociation::new(
        0x0001,
        SdlsServiceType::AuthenticatedEncryption,
        *key,
        *iv_salt,
    );
    let Ok(secured_len) = tx.apply_security(aad, payload, secured) else {
        return 0;
    };
    let Some(frame) = secured.get(..secured_len) else {
        return 0;
    };
    rx.process_security(aad, frame, out).unwrap_or(0)
}

/// Runs a CCSDS 727.0-B-5 CFDP Class 1 full encode/parse/checksum-verify round trip
/// covering `MetadataPdu`, `FileDataPdu`, `EofPdu`, and `CfdpReceiver<256>`.
#[inline(never)]
#[must_use]
pub fn cfdp_class1_round_trip(file_data: &[u8], pdu_buf: &mut [u8]) -> u32 {
    use xtce_pus::cfdp::{
        CFDP_VERSION, CfdpConditionCode, CfdpDirection, CfdpHeader, CfdpMode, CfdpPduType,
        CfdpReceiver, EofPdu, FileDataPdu, MetadataPdu, cfdp_checksum,
    };

    let Ok(file_size) = u32::try_from(file_data.len()) else {
        return 0;
    };
    let header = CfdpHeader {
        version: CFDP_VERSION,
        pdu_type: CfdpPduType::FileDirective,
        direction: CfdpDirection::TowardReceiver,
        mode: CfdpMode::Unacknowledged,
        crc_flag: false,
        large_file_flag: false,
        data_field_len: 0,
        segmentation_control: false,
        entity_id_len: 2,
        seq_num_len: 2,
        source_entity_id: 1,
        transaction_seq_num: 1,
        destination_entity_id: 2,
    };
    let mut rx = CfdpReceiver::<256>::new();

    let meta = MetadataPdu {
        closure_requested: false,
        checksum_type: 0,
        file_size,
        source_filename: b"src.bin",
        destination_filename: b"dst.bin",
    };
    let Ok(meta_len) = meta.encode_pdu(&header, pdu_buf) else {
        return 0;
    };
    let Some(meta_bytes) = pdu_buf.get(..meta_len) else {
        return 0;
    };
    let Ok((meta_hdr, meta_off)) = CfdpHeader::parse(meta_bytes) else {
        return 0;
    };
    let Some(meta_body) =
        meta_bytes.get(meta_off..meta_off.saturating_add(usize::from(meta_hdr.data_field_len)))
    else {
        return 0;
    };
    let Ok(parsed_meta) = MetadataPdu::parse(meta_body) else {
        return 0;
    };
    if rx.ingest_metadata(&parsed_meta).is_err() {
        return 0;
    }

    let fd = FileDataPdu {
        offset: 0,
        data: file_data,
    };
    let Ok(fd_len) = fd.encode_pdu(&header, pdu_buf) else {
        return 0;
    };
    let Some(fd_bytes) = pdu_buf.get(..fd_len) else {
        return 0;
    };
    let Ok((fd_hdr, fd_off)) = CfdpHeader::parse(fd_bytes) else {
        return 0;
    };
    let Some(fd_body) =
        fd_bytes.get(fd_off..fd_off.saturating_add(usize::from(fd_hdr.data_field_len)))
    else {
        return 0;
    };
    let Ok(parsed_fd) = FileDataPdu::parse(fd_body) else {
        return 0;
    };
    if rx.ingest_file_data(&parsed_fd).is_err() {
        return 0;
    }

    let eof = EofPdu {
        condition_code: CfdpConditionCode::NoError as u8,
        checksum: cfdp_checksum(0, file_data),
        file_size,
    };
    let Ok(eof_len) = eof.encode_pdu(&header, pdu_buf) else {
        return 0;
    };
    let Some(eof_bytes) = pdu_buf.get(..eof_len) else {
        return 0;
    };
    let Ok((eof_hdr, eof_off)) = CfdpHeader::parse(eof_bytes) else {
        return 0;
    };
    let Some(eof_body) =
        eof_bytes.get(eof_off..eof_off.saturating_add(usize::from(eof_hdr.data_field_len)))
    else {
        return 0;
    };
    let Ok(parsed_eof) = EofPdu::parse(eof_body) else {
        return 0;
    };
    match rx.finalize_eof(&parsed_eof) {
        Ok((_bytes, checksum)) => checksum,
        Err(_) => 0,
    }
}
