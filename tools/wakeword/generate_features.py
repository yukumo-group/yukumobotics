#!/usr/bin/env python3
"""Generate augmented spectrogram mmaps for fumofumo training."""

import os
from pathlib import Path

from mmap_ninja.ragged import RaggedMmap

from microwakeword.audio.augmentation import Augmentation
from microwakeword.audio.clips import Clips
from microwakeword.audio.spectrograms import SpectrogramGeneration

TRAIN_DIR = Path(__file__).resolve().parents[2] / "firmware" / ".wakeword-train"


def main() -> None:
    os.chdir(TRAIN_DIR)
    clips = Clips(
        input_directory="generated_samples",
        file_pattern="*.wav",
        max_clip_duration_s=None,
        remove_silence=False,
        random_split_seed=10,
        split_count=0.1,
    )
    augmenter = Augmentation(
        augmentation_duration_s=3.6,
        augmentation_probabilities={
            "SevenBandParametricEQ": 0.1,
            "TanhDistortion": 0.1,
            "PitchShift": 0.05,
            "BandStopFilter": 0.1,
            "AddColorNoise": 0.1,
            "AddBackgroundNoise": 0.75,
            "Gain": 1.0,
            "RIR": 0.5,
        },
        impulse_paths=["mit_rirs"],
        background_paths=["fma_16k", "audioset_16k"],
        background_min_snr_db=-5,
        background_max_snr_db=10,
        min_jitter_s=0.195,
        max_jitter_s=0.205,
    )

    output_dir = "generated_augmented_features"
    os.makedirs(output_dir, exist_ok=True)

    for split in ["training", "validation", "testing"]:
        out_dir = os.path.join(output_dir, split)
        os.makedirs(out_dir, exist_ok=True)

        split_name = "train"
        repetition = 2
        spectrograms = SpectrogramGeneration(
            clips=clips,
            augmenter=augmenter,
            slide_frames=10,
            step_ms=10,
        )
        if split == "validation":
            split_name = "validation"
            repetition = 1
        elif split == "testing":
            split_name = "test"
            repetition = 1
            spectrograms = SpectrogramGeneration(
                clips=clips,
                augmenter=augmenter,
                slide_frames=1,
                step_ms=10,
            )

        mmap_dir = os.path.join(out_dir, "wakeword_mmap")
        if os.path.exists(mmap_dir):
            print(f"skip existing {mmap_dir}")
            continue

        print(f"generating {split} -> {mmap_dir}")
        RaggedMmap.from_generator(
            out_dir=mmap_dir,
            sample_generator=spectrograms.spectrogram_generator(
                split=split_name, repeat=repetition
            ),
            batch_size=100,
            verbose=True,
        )


if __name__ == "__main__":
    main()
