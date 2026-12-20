# Speech, audio and multimodal model considerations

Supplements the core training guidance for models that consume audio waveforms or combine modalities such as image and text. Task metrics, data handling and memory behave differently from single-modality image or text models.

Freshness: verify against current PyTorch, torchaudio and Transformers documentation for processor and feature-extractor APIs; last reviewed 2026-12.

## Audio data fundamentals
- **Sample rate is part of the contract.** Pretrained speech models expect a specific rate (16 kHz is common for speech recognition). Resample every input to the model's rate before feature extraction; a mismatch silently degrades accuracy rather than raising an error.
- **Channels and format.** Convert to mono when the model expects it; normalise amplitude consistently; decode compressed formats with a fixed library version because decoders can differ slightly.
- **Features.** Classic pipelines compute log-mel spectrograms (window length, hop length, number of mel bins); self-supervised encoders often take raw normalised waveforms. Use the feature extractor that ships with the pretrained checkpoint so training and serving use identical parameters.
- **Length variation.** Clips range from under a second to hours. Batch by similar duration to reduce padding; pass attention masks so padded frames are ignored; chunk long recordings with overlap and stitch outputs.
- **Silence and voice activity.** Voice activity detection trims silence, reduces compute and lowers hallucination risk in generative speech models on silent segments.

## Audio augmentation
| Technique | Use | Caution |
|---|---|---|
| Additive noise / background mixing | Robustness to real environments | Keep a clean evaluation set and a noisy one; do not mix test noise sources into training |
| Speed or tempo perturbation | Speaker and rate variety | Alters pitch with naive resampling; label timings shift |
| Time and frequency masking on spectrograms | Regularisation for ASR | Masks too wide remove whole words |
| Room impulse response convolution | Far-field robustness | Use impulse responses disjoint from evaluation |
| Gain and codec simulation | Telephone or compressed channels | Match deployment channel characteristics |

## Speech metrics
- **Word error rate (WER)** = (substitutions + deletions + insertions) / reference words. It can exceed 100 percent. Normalise text identically for reference and hypothesis (case, punctuation, numerals) and report the normaliser, or numbers are not comparable.
- **Character error rate (CER)** for languages without whitespace word boundaries or for short tokens.
- Report per-condition slices: accent or dialect, noise level, microphone or channel, speaker demographics where lawful and consented, utterance length.
- Audio classification uses the usual classification metrics; sound-event detection needs event-level or segment-level F1 with an explicit time tolerance.
- Streaming systems additionally need latency metrics: time to first partial result, final-result latency after end of speech, and real-time factor (processing time / audio duration; below 1 means faster than real time).

## Streaming versus offline speech models
| Aspect | Offline | Streaming |
|---|---|---|
| Context | Full utterance, bidirectional | Limited look-ahead, causal or chunked attention |
| Accuracy | Higher | Lower; depends on chunk and look-ahead size |
| Latency | Whole clip | Partial results within a chunk |
| Engineering | Batch-friendly | Stateful sessions, endpointing, backpressure |

Choose streaming only when users need incremental results; otherwise offline batch processing is simpler and more accurate.

## Multimodal models
- **Processors.** A multimodal checkpoint usually pairs a tokenizer with an image processor or feature extractor. Load them together from the same checkpoint revision; image size, normalisation mean and standard deviation, and special tokens must match pretraining.
- **Context cost.** Images and audio are converted into many embedding positions; one high-resolution image can consume hundreds to thousands of positions in a language model's context. Budget memory and latency per modality, and downscale or tile deliberately.
- **Alignment and pairing quality.** Contrastive and captioning models learn from paired data; noisy or mismatched pairs dominate errors. Audit a sample of pairs and remove near-duplicates across train and evaluation splits for every modality.
- **Missing modalities.** Decide whether the system must work when one modality is absent, and test that path explicitly rather than feeding zeros.
- **Freezing strategy.** Common recipes freeze large pretrained encoders and train adapters or projection layers first, then unfreeze selectively with a lower learning rate. Measure whether unfreezing helps on held-out data.
- **Evaluation.** Evaluate each capability separately (retrieval recall at k for image-text retrieval, task accuracy for visual question answering, grounding accuracy for localisation) and check for answers that ignore the non-text input, for example by testing with the image removed or replaced.
- **Safety and privacy.** Images and voice are biometric or personal data in many jurisdictions; apply consent, retention and access controls, and avoid logging raw media.

## Memory and throughput notes
- Spectrogram and waveform tensors are large; decode and featurise in DataLoader workers, cache features when the extractor is fixed, and pin memory.
- Attention over long audio frame sequences grows quadratically in memory for full attention; use chunking, downsampling front ends, or efficient attention kernels.
- For multimodal batches, sort or bucket by the dominant cost (sequence length including image positions) to reduce padding.

## Acceptance checks
- [ ] Sample rate, channel layout and feature parameters asserted in code and matched to the checkpoint.
- [ ] Text normaliser for WER/CER fixed, versioned and applied to both sides.
- [ ] Metrics sliced by acoustic condition and speaker group where lawful.
- [ ] Streaming latency and real-time factor measured on target hardware if streaming.
- [ ] Multimodal processor loaded from the same revision as the model; missing-modality behaviour tested.
- [ ] Consent and retention rules for audio and images documented.
