#!/usr/bin/env python3
"""Offline CC0 1.0 audio -> compact mono 16 kHz 4-bit IMA-ADPCM sample bank encoder.

Produces individual .adpcm files under Audio/Assets/ (headerless 4-bit IMA-ADPCM nibbles,
low nibble first, predictor=0, step_index=0) plus an embedded manifest summary.
Zero runtime Rust dependencies needed in Audio/Sample_Bank.rs!
"""

import os
import struct
import subprocess
import tempfile
import wave

STEP_TABLE = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45,
    50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230,
    253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963,
    1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327,
    3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487,
    12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
]
INDEX_TABLE = [-1, -1, -1, -1, 2, 4, 6, 8, -1, -1, -1, -1, 2, 4, 6, 8]

TARGET_SR = 16000


def read_wav_mono_f32(wav_path):
    with wave.open(wav_path, "rb") as w:
        nch = w.getnchannels()
        sw = w.getsampwidth()
        sr = w.getframerate()
        nframes = w.getnframes()
        raw = w.readframes(nframes)
    if sw == 2:
        vals = struct.unpack(f"<{nframes * nch}h", raw)
        mono = [sum(vals[i * nch : (i + 1) * nch]) / (nch * 32768.0) for i in range(nframes)]
    elif sw == 3:
        mono = []
        for i in range(nframes):
            acc = 0.0
            for c in range(nch):
                off = (i * nch + c) * 3
                b0, b1, b2 = raw[off], raw[off + 1], raw[off + 2]
                v = b0 | (b1 << 8) | (b2 << 16)
                if v & 0x800000:
                    v -= 0x1000000
                acc += v / 8388608.0
            mono.append(acc / nch)
    else:
        raise ValueError(f"Unsupported sample width {sw} in {wav_path}")
    return sr, mono


def resample_linear(samples, src_sr, dst_sr, max_sec):
    if src_sr == dst_sr:
        out = samples
    else:
        ratio = src_sr / dst_sr
        n_out = max(1, int(len(samples) / ratio))
        out = []
        for i in range(n_out):
            pos = i * ratio
            i0 = int(pos)
            frac = pos - i0
            i1 = min(i0 + 1, len(samples) - 1)
            out.append(samples[i0] * (1.0 - frac) + samples[i1] * frac)
    max_n = int(max_sec * dst_sr)
    if len(out) > max_n:
        out = out[:max_n]
        fade = min(400, len(out) // 4)
        for k in range(fade):
            out[len(out) - fade + k] *= 1.0 - (k / fade)
    # Trim leading/trailing dead silence lightly and peak-normalize to 0.92
    peak = max((abs(x) for x in out), default=0.0)
    if peak > 1e-4:
        g = 0.92 / peak
        out = [max(-1.0, min(1.0, x * g)) for x in out]
    # Pad even sample count for ADPCM byte packing
    if len(out) % 2 == 1:
        out.append(0.0)
    return out


def encode_ima_adpcm(samples):
    pred = 0
    step_idx = 0
    out = bytearray()
    nibble_buf = 0
    high = False
    for x in samples:
        target = int(round(max(-1.0, min(1.0, x)) * 32767.0))
        step = STEP_TABLE[step_idx]
        diff = target - pred
        nibble = 0
        if diff < 0:
            nibble = 8
            diff = -diff
        delta = step >> 3
        if diff >= step:
            nibble |= 4
            diff -= step
            delta += step
        if diff >= (step >> 1):
            nibble |= 2
            diff -= step >> 1
            delta += step >> 1
        if diff >= (step >> 2):
            nibble |= 1
            delta += step >> 2
        if nibble & 8:
            pred -= delta
        else:
            pred += delta
        if pred > 32767:
            pred = 32767
        elif pred < -32768:
            pred = -32768
        step_idx += INDEX_TABLE[nibble]
        if step_idx < 0:
            step_idx = 0
        elif step_idx > 88:
            step_idx = 88

        if not high:
            nibble_buf = nibble & 0x0F
            high = True
        else:
            out.append(nibble_buf | ((nibble & 0x0F) << 4))
            high = False
    return bytes(out)


def read_ieee_or_pcm_wav(path):
    with open(path, "rb") as f:
        data = f.read()
    pos = 12
    fmt = 0
    nch = 1
    sr = 44100
    bits = 16
    pcm = b""
    while pos + 8 <= len(data):
        cid = data[pos : pos + 4]
        csz = struct.unpack_from("<I", data, pos + 4)[0]
        pos += 8
        chunk = data[pos : pos + csz]
        pos += csz + (csz & 1)
        if cid == b"fmt ":
            fmt, nch, sr, _br, _ba, bits = struct.unpack_from("<HHIIHH", chunk, 0)
        elif cid == b"data":
            pcm = chunk
    if fmt == 3 and bits == 32:
        nframes = len(pcm) // (4 * nch)
        vals = struct.unpack(f"<{nframes * nch}f", pcm[: nframes * nch * 4])
        mono = [sum(vals[i * nch : (i + 1) * nch]) / nch for i in range(nframes)]
        return sr, mono
    return read_wav_mono_f32(path)


def decode_any(src_path, tmp_dir):
    if src_path.lower().endswith(".wav"):
        return read_ieee_or_pcm_wav(src_path)
    wav_path = os.path.join(tmp_dir, "tmp.wav")
    subprocess.run(["oggdec", "-Q", "-o", wav_path, src_path], check=True)
    return read_wav_mono_f32(wav_path)


def main():
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    aud = os.path.join(root, "assets_staging", "audio_cc0")
    out_dir = os.path.join(root, "Audio", "Assets")
    os.makedirs(out_dir, exist_ok=True)

    clips = [
        # (source_rel, out_name, max_sec)
        ("kenney_impact/footstep_carpet_000.ogg", "Footstep_Carpet_One.adpcm", 0.35),
        ("kenney_impact/footstep_carpet_001.ogg", "Footstep_Carpet_Two.adpcm", 0.35),
        ("kenney_impact/footstep_carpet_002.ogg", "Footstep_Carpet_Three.adpcm", 0.35),
        ("kenney_impact/footstep_concrete_000.ogg", "Footstep_Concrete_One.adpcm", 0.32),
        ("kenney_impact/footstep_concrete_001.ogg", "Footstep_Concrete_Two.adpcm", 0.32),
        ("kenney_impact/footstep_concrete_002.ogg", "Footstep_Concrete_Three.adpcm", 0.32),
        ("kenney_impact/footstep_wood_000.ogg", "Footstep_Wood_One.adpcm", 0.35),
        ("kenney_impact/footstep_wood_001.ogg", "Footstep_Wood_Two.adpcm", 0.35),
        ("kenney_impact/footstep_wood_002.ogg", "Footstep_Wood_Three.adpcm", 0.35),
        ("kenney_impact/footstep_grass_000.ogg", "Footstep_Grass_One.adpcm", 0.40),
        ("kenney_impact/footstep_grass_001.ogg", "Footstep_Grass_Two.adpcm", 0.40),
        ("kenney_rpg/footstep00.ogg", "Footstep_Hard_One.adpcm", 0.35),
        ("kenney_rpg/footstep02.ogg", "Footstep_Hard_Two.adpcm", 0.35),
        ("kenney_impact/impactMetal_heavy_000.ogg", "Impact_Metal_Heavy_One.adpcm", 0.70),
        ("kenney_impact/impactMetal_light_000.ogg", "Impact_Metal_Light_One.adpcm", 0.50),
        ("kenney_impact/impactGlass_medium_000.ogg", "Impact_Glass_One.adpcm", 0.50),
        ("kenney_impact/impactSoft_heavy_000.ogg", "Land_Soft_One.adpcm", 0.40),
        ("kenney_impact/impactPlank_medium_000.ogg", "Land_Wood_One.adpcm", 0.45),
        ("kenney_rpg/cloth1.ogg", "Cloth_Rustle_One.adpcm", 0.45),
        ("kenney_rpg/cloth2.ogg", "Cloth_Rustle_Two.adpcm", 0.45),
        ("kenney_rpg/creak1.ogg", "Corridor_Creak_One.adpcm", 1.00),
        ("kenney_rpg/creak2.ogg", "Corridor_Creak_Two.adpcm", 1.00),
        ("kenney_rpg/doorOpen_1.ogg", "Door_Open_One.adpcm", 1.10),
        ("kenney_rpg/doorClose_1.ogg", "Door_Close_One.adpcm", 0.85),
        ("kenney_rpg/metalLatch.ogg", "Fuse_Latch_One.adpcm", 0.60),
        ("kenney_rpg/metalClick.ogg", "Metal_Click_One.adpcm", 0.45),
        ("kenney_rpg/bookFlip1.ogg", "Page_Flip_One.adpcm", 0.55),
        ("kenney_ui/click1.ogg", "Interface_Click_One.adpcm", 0.20),
        ("kenney_ui/switch1.ogg", "Flashlight_Switch_On.adpcm", 0.25),
        ("kenney_ui/switch2.ogg", "Flashlight_Switch_Off.adpcm", 0.25),
        ("misc_cc0/water_drop.wav", "Water_Drop_One.adpcm", 0.70),
        ("misc_cc0/camera_shutter.wav", "Camera_Shutter_One.adpcm", 0.45),
    ]

    total = 0
    with tempfile.TemporaryDirectory() as tmp:
        for rel, out_name, max_s in clips:
            sr, mono = decode_any(os.path.join(aud, rel), tmp)
            rs = resample_linear(mono, sr, TARGET_SR, max_s)
            enc = encode_ima_adpcm(rs)
            out_p = os.path.join(out_dir, out_name)
            with open(out_p, "wb") as f:
                f.write(enc)
            total += len(enc)
            print(f"{out_name:30s} {len(rs):5d} samples ({len(rs)/TARGET_SR:.2f}s) -> {len(enc):5d} B")
    print(f"TOTAL AUDIO BANK ({len(clips)} clips): {total} B ({total/1024:.1f} KB)")


if __name__ == "__main__":
    main()
