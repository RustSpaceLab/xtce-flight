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

/// Runs a CCSDS 232.1-B-2 COP-1 Go-Back-N round trip exercising `Farm1State`,
/// `Fop1State<8>`, `accept_ad_frame`, `build_clcw`, `process_clcw`,
/// `accept_bc_unlock`, and `apply_unlock_complete`.
#[inline(never)]
#[must_use]
pub fn cop1_fop_farm_round_trip(vcid: u8, window: u8, lockout_ns: u8) -> u8 {
    use xtce_pus::cop1::{Farm1Decision, Farm1State, Fop1Action, Fop1State};

    let Ok(mut farm) = Farm1State::new(vcid, window, window) else {
        return 0xFF;
    };
    let mut fop: Fop1State<8> = Fop1State::new(window, 3);

    let Ok(ns0) = fop.send_ad_frame() else {
        return 0xFE;
    };
    let Ok(ns1) = fop.send_ad_frame() else {
        return 0xFD;
    };

    let mut acc = 0u8;
    if matches!(farm.accept_ad_frame(ns0), Farm1Decision::Accepted { .. }) {
        acc = acc.wrapping_add(1);
    }
    if matches!(farm.accept_ad_frame(ns1), Farm1Decision::Accepted { .. }) {
        acc = acc.wrapping_add(1);
    }

    let clcw_ack = farm.build_clcw();
    if matches!(fop.process_clcw(&clcw_ack), Fop1Action::Acknowledged { .. }) {
        acc = acc.wrapping_add(1);
    }

    if matches!(
        farm.accept_ad_frame(lockout_ns),
        Farm1Decision::LockoutEntered { .. }
    ) {
        let clcw_lock = farm.build_clcw();
        if matches!(
            fop.process_clcw(&clcw_lock),
            Fop1Action::LockoutDetected { .. }
        ) {
            farm.accept_bc_unlock();
            let clcw_unlock = farm.build_clcw();
            fop.apply_unlock_complete(clcw_unlock.report_value);
            acc = acc.wrapping_add(clcw_unlock.farm_b_counter);
        }
    }

    acc.wrapping_add(fop.nn_r()).wrapping_add(farm.v_r())
}

/// Runs a CCSDS uplink framing, BCH(63,56) SEC-DED, SipHash-2-4 telecommand
/// authentication, and ECSS PUS-C HIL responder round trip exercising
/// `PusResponder`, `encode_tc`, `encode_tc_frame`, `encode_cltu`,
/// `decode_cltu`, `bch63_56_decode`, and `TcSecurityGate`.
#[inline(never)]
#[must_use]
pub fn pus_hil_and_cltu_round_trip(
    key: &[u8; xtce_pus::security::AUTH_KEY_LEN],
    service_subtype: u16,
    app_data: &[u8],
    tc_buf: &mut [u8],
    frame_buf: &mut [u8],
    cltu_buf: &mut [u8],
    decoded_buf: &mut [u8],
) -> usize {
    use xtce_pus::ccsds_link::{
        BCH_CODEBLOCK_LEN, CLTU_START_SEQ, TC_PRIMARY_HEADER_LEN, TcFrameHeader, bch63_56_decode,
        decode_cltu, encode_cltu, encode_tc_frame,
    };
    use xtce_pus::hil::{MAX_HIL_FRAME_LEN, PusResponder};
    use xtce_pus::packet::{AckFlags, TcParams, encode_tc};
    use xtce_pus::security::TcSecurityGate;

    let [service, subtype] = service_subtype.to_be_bytes();
    let mut gate = TcSecurityGate::new(*key);
    let Ok(verified_payload) = gate.verify_and_strip(app_data) else {
        return 0;
    };

    let Ok(tc_len) = encode_tc(
        &TcParams {
            apid: 0x010,
            sequence_count: 1,
            ack: AckFlags::ACCEPT_AND_COMPLETE,
            service,
            subtype,
            source_id: 0x0042,
        },
        verified_payload,
        tc_buf,
    ) else {
        return 0;
    };
    let Some(tc_bytes) = tc_buf.get(..tc_len) else {
        return 0;
    };

    let header = TcFrameHeader {
        version: 0,
        bypass_flag: false,
        control_command_flag: false,
        spacecraft_id: 0x0155,
        virtual_channel_id: 1,
        frame_length: 0,
        frame_sequence_number: 0,
    };
    let Ok(frame_len) = encode_tc_frame(&header, tc_bytes, true, frame_buf) else {
        return 0;
    };
    let Some(frame_bytes) = frame_buf.get(..frame_len) else {
        return 0;
    };

    let Ok(cltu_len) = encode_cltu(frame_bytes, cltu_buf) else {
        return 0;
    };
    let Some(cltu_bytes) = cltu_buf.get_mut(..cltu_len) else {
        return 0;
    };
    let bch_start = CLTU_START_SEQ.len();
    if let Some(bch_end) = bch_start.checked_add(BCH_CODEBLOCK_LEN) {
        if let Some(block_slice) = cltu_bytes.get_mut(bch_start..bch_end) {
            if let Ok(block_arr) = <&mut [u8; BCH_CODEBLOCK_LEN]>::try_from(block_slice) {
                let _ = bch63_56_decode(block_arr);
            }
        }
    }

    let Ok((decoded_len, corrected)) = decode_cltu(cltu_bytes, decoded_buf) else {
        return 0;
    };
    let Some(decoded_tc_frame) = decoded_buf.get(..decoded_len) else {
        return 0;
    };
    let Some(after_hdr) = decoded_tc_frame.get(TC_PRIMARY_HEADER_LEN..) else {
        return 0;
    };
    let Some(rx_tc) = after_hdr.get(..tc_len) else {
        return 0;
    };

    let mut responder = PusResponder::new(0x010, 0x0001);
    let mut out_frames = [[0u8; MAX_HIL_FRAME_LEN]; 4];
    let mut out_lens = [0usize; 4];
    responder
        .process_telecommand(rx_tc, &mut out_frames, &mut out_lens)
        .unwrap_or(0)
        .saturating_add(corrected)
}

/// Runs a CCSDS 131.0-B-5 CADU RS(255,223) encode, error-injection, pseudo-derandomize,
/// and decode round trip exercising `encode_cadu_rs255_223` and `decode_cadu_rs255_223`.
#[inline(never)]
#[must_use]
pub fn cadu_rs255_223_round_trip(
    msg: &[u8; xtce_pus::coding::RS_K],
    cadu_buf: &mut [u8; xtce_pus::coding::CADU_RS255_LEN],
    decoded_msg: &mut [u8; xtce_pus::coding::RS_K],
    error_offsets: &[usize],
    error_mask: u8,
) -> usize {
    use xtce_pus::coding::{CADU_ASM, decode_cadu_rs255_223, encode_cadu_rs255_223};

    encode_cadu_rs255_223(msg, cadu_buf);

    for &offset in error_offsets {
        if let Some(byte) = CADU_ASM
            .len()
            .checked_add(offset)
            .and_then(|pos| cadu_buf.get_mut(pos))
        {
            *byte ^= error_mask;
        }
    }

    let Ok(corrected) = decode_cadu_rs255_223(cadu_buf, decoded_msg) else {
        return 0;
    };
    if decoded_msg == msg { corrected } else { 0 }
}

fn cfdp_body_slice(buf: &[u8], wire_len: usize) -> Option<&[u8]> {
    let pdu = buf.get(..wire_len)?;
    let (hdr, off) = xtce_pus::cfdp::CfdpHeader::parse(pdu).ok()?;
    pdu.get(off..off.saturating_add(usize::from(hdr.data_field_len)))
}

fn retransmit_cfdp_gaps(
    rx: &mut xtce_pus::cfdp::CfdpClass2Receiver<256, 8>,
    file_data: &[u8],
    header: &xtce_pus::cfdp::CfdpHeader,
    pdu_buf: &mut [u8],
) -> bool {
    use xtce_pus::cfdp::{CfdpClass2Sender, FileDataPdu};

    let mut missing = [(0u32, 0u32); 8];
    let gap_count = rx.collect_missing_segments(&mut missing);
    let Some(gaps) = missing.get(..gap_count) else {
        return false;
    };
    for &(seg_start, seg_end) in gaps {
        let mut cursor = seg_start;
        while cursor < seg_end {
            let Ok((wire_len, next)) =
                CfdpClass2Sender::retransmit_gap(file_data, cursor, seg_end, 32, header, pdu_buf)
            else {
                return false;
            };
            if next <= cursor {
                return false;
            }
            let Some(Ok(fd)) = cfdp_body_slice(pdu_buf, wire_len).map(FileDataPdu::parse) else {
                return false;
            };
            if rx.ingest_file_data(&fd).is_err() {
                return false;
            }
            cursor = next;
        }
    }
    true
}

/// Runs a CCSDS 727.0-B-5 CFDP Class 2 (acknowledged) round trip exercising
/// `CfdpClass2Receiver<256, 8>` and `CfdpClass2Sender`: drops the middle chunk,
/// then drives `EOF` -> `ACK(EOF)` -> `collect_missing_segments` -> `retransmit_gap`
/// -> `try_complete` -> `FinishedPdu` -> `ACK(Finished)`.
#[inline(never)]
#[must_use]
pub fn cfdp_class2_round_trip(
    file_data: &[u8],
    gap_start: usize,
    gap_end: usize,
    pdu_buf: &mut [u8],
) -> bool {
    use xtce_pus::cfdp::{
        AckPdu, CFDP_VERSION, CfdpClass2Receiver, CfdpClass2Sender, CfdpConditionCode,
        CfdpDirection, CfdpHeader, CfdpMode, CfdpPduType, EofPdu, FileDataPdu, FinishedPdu,
        MetadataPdu, cfdp_checksum,
    };

    let Ok(file_size) = u32::try_from(file_data.len()) else {
        return false;
    };
    let (Some(first), Some(last), Ok(last_off)) = (
        file_data.get(..gap_start),
        file_data.get(gap_end..),
        u32::try_from(gap_end),
    ) else {
        return false;
    };
    let header = CfdpHeader {
        version: CFDP_VERSION,
        pdu_type: CfdpPduType::FileDirective,
        direction: CfdpDirection::TowardReceiver,
        mode: CfdpMode::Acknowledged,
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
    let mut rx = CfdpClass2Receiver::<256, 8>::new();
    let mut tx = CfdpClass2Sender::new();
    let meta = MetadataPdu {
        closure_requested: true,
        checksum_type: 0,
        file_size,
        source_filename: b"src.bin",
        destination_filename: b"dst.bin",
    };
    if rx.ingest_metadata(&meta).is_err()
        || rx
            .ingest_file_data(&FileDataPdu {
                offset: 0,
                data: first,
            })
            .is_err()
        || rx
            .ingest_file_data(&FileDataPdu {
                offset: last_off,
                data: last,
            })
            .is_err()
    {
        return false;
    }

    let eof = EofPdu {
        condition_code: CfdpConditionCode::NoError as u8,
        checksum: cfdp_checksum(0, file_data),
        file_size,
    };
    let Ok(eof_ack) = rx.ingest_eof(&eof) else {
        return false;
    };
    let Ok(ack_len) = eof_ack.encode_pdu(&header, pdu_buf) else {
        return false;
    };
    let Some(Ok(parsed_eof_ack)) = cfdp_body_slice(pdu_buf, ack_len).map(AckPdu::parse) else {
        return false;
    };
    if tx.ingest_eof_ack(&parsed_eof_ack).is_err()
        || !retransmit_cfdp_gaps(&mut rx, file_data, &header, pdu_buf)
    {
        return false;
    }

    let Ok(Some(finished)) = rx.try_complete() else {
        return false;
    };
    let Ok(fin_len) = finished.encode_pdu(&header, pdu_buf) else {
        return false;
    };
    let Some(Ok(parsed_fin)) = cfdp_body_slice(pdu_buf, fin_len).map(FinishedPdu::parse) else {
        return false;
    };
    let Ok(fin_ack) = tx.ingest_finished(&parsed_fin) else {
        return false;
    };
    let Ok(fin_ack_len) = fin_ack.encode_pdu(&header, pdu_buf) else {
        return false;
    };
    let Some(Ok(parsed_fin_ack)) = cfdp_body_slice(pdu_buf, fin_ack_len).map(AckPdu::parse) else {
        return false;
    };
    if rx.ingest_finished_ack(&parsed_fin_ack).is_err() {
        return false;
    }
    rx.is_complete() && tx.is_complete()
}

/// Runs a CCSDS 131.0-B-5 depth-5 interleaved CADU RS(255,223) encode, contiguous
/// burst-error injection, and decode round trip exercising `encode_cadu_interleaved`
/// and `decode_cadu_interleaved`.
#[inline(never)]
#[must_use]
pub fn cadu_interleaved_i5_round_trip(
    msg: &[u8; xtce_pus::coding::RS_I5_MSG_LEN],
    cadu_buf: &mut [u8; xtce_pus::coding::CADU_RS255_I5_LEN],
    decoded_msg: &mut [u8; xtce_pus::coding::RS_I5_MSG_LEN],
    burst_offset: usize,
    burst_len: usize,
    error_mask: u8,
) -> usize {
    use xtce_pus::coding::{CADU_ASM, decode_cadu_interleaved, encode_cadu_interleaved};

    if encode_cadu_interleaved(5, msg, cadu_buf).is_err() {
        return 0;
    }

    let start = CADU_ASM.len().saturating_add(burst_offset);
    let end = start.saturating_add(burst_len);
    if let Some(burst) = cadu_buf.get_mut(start..end) {
        for byte in burst {
            *byte ^= error_mask;
        }
    }

    let Ok(corrected) = decode_cadu_interleaved(5, cadu_buf, decoded_msg) else {
        return 0;
    };
    if decoded_msg == msg { corrected } else { 0 }
}
