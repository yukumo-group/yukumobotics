#!/usr/bin/env python3
"""Generate ふもふも samples with the requested tone contour and varied speaking rates."""

from __future__ import annotations

import wave
from pathlib import Path

import librosa
import numpy as np
import soundfile as sf
from piper_tts import PiperVoice
from piper_tts.config import SynthesisConfig

ROOT = Path(__file__).resolve().parents[2]
TRAIN_DIR = ROOT / "firmware" / ".wakeword-train"
MODEL = TRAIN_DIR / "piper-sample-generator" / "voices" / "ja_JP-hi_fi_captain-medium.onnx"
OUT_DIR = TRAIN_DIR / "generated_samples"
COUNT = 2400
TARGET_SR = 16_000

# ふ(偏低/三声走向) も(一声略低) ふ(一声略高) も(一声略高)
# 低起后抬高。男声上额外的 ↑ 容易把 も 合成成 ま，所以只保留这一组。
ACCENT_PATTERNS = [
    ["ɸ", "ɯ", "↑", "m", "o", "ɸ", "ɯ", "↑", "m", "o", "."],
]


def write_wav(path: Path, audio: np.ndarray, sample_rate: int) -> None:
    pcm = np.clip(audio, -1.0, 1.0)
    pcm16 = (pcm * 32767.0).astype(np.int16)
    with wave.open(str(path), "wb") as wav:
        wav.setnchannels(1)
        wav.setsampwidth(2)
        wav.setframerate(sample_rate)
        wav.writeframes(pcm16.tobytes())


def synthesize(
    voice: PiperVoice,
    phonemes: list[str],
    speaker: int,
    length_scale: float,
    noise_scale: float,
    noise_w_scale: float,
) -> np.ndarray:
    ids = voice.phonemes_to_ids(phonemes)
    cfg = SynthesisConfig(
        speaker_id=speaker,
        length_scale=length_scale,
        noise_scale=noise_scale,
        noise_w_scale=noise_w_scale,
    )
    audio = np.asarray(voice.phoneme_ids_to_audio(ids, cfg), dtype=np.float32)
    if audio.ndim > 1:
        audio = audio.reshape(-1)
    return audio


def main() -> None:
    if not MODEL.exists():
        raise SystemExit(f"missing Piper voice: {MODEL}")

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    for old in OUT_DIR.glob("*.wav"):
        old.unlink()

    voice = PiperVoice.load(str(MODEL))
    rng = np.random.default_rng(22)

    for index in range(COUNT):
        speaker = index % 2
        phonemes = ACCENT_PATTERNS[0]
        audio_16k = None
        for _attempt in range(6):
            # 1.00 ≈ 快，1.80 ≈ 慢。语速只靠 Piper length_scale，避免二次拉伸把辅音抹糊。
            length_scale = float(rng.uniform(1.00, 1.80))
            noise_scale = float(rng.uniform(0.33, 0.48))
            noise_w_scale = float(rng.uniform(0.28, 0.40))
            audio = synthesize(
                voice, phonemes, speaker, length_scale, noise_scale, noise_w_scale
            )
            audio_16k = librosa.resample(audio, orig_sr=voice.config.sample_rate, target_sr=TARGET_SR)
            duration = len(audio_16k) / TARGET_SR
            if 1.00 <= duration <= 2.30:
                break
        else:
            raise RuntimeError(f"sample {index} stayed outside 1.00-2.30s")

        peak = float(np.max(np.abs(audio_16k))) if audio_16k.size else 0.0
        if peak > 0:
            audio_16k = audio_16k / peak * float(rng.uniform(0.55, 0.95))

        write_wav(OUT_DIR / f"{index}.wav", audio_16k, TARGET_SR)
        if (index + 1) % 100 == 0:
            print(f"generated {index + 1}/{COUNT}")

    durations = []
    for wav in sorted(OUT_DIR.glob("*.wav"), key=lambda p: int(p.stem)):
        info = sf.info(str(wav))
        durations.append(info.duration)
    print(
        f"wrote {len(durations)} samples, duration "
        f"{min(durations):.2f}-{max(durations):.2f}s median {float(np.median(durations)):.2f}s"
    )


if __name__ == "__main__":
    main()
