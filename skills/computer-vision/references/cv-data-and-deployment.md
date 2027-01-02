# Vision data and deployment

Practical procedures for building trustworthy image datasets and fitting vision models into real deployment budgets.

Freshness: verify augmentation and export APIs against current torchvision and runtime documentation; last reviewed 2026-12.

## Labelling quality assurance
1. **Guide**: class definitions with positive and negative example images, rules for occlusion, truncation, reflections, groups of objects, minimum object size, and when to mark "ignore" or "uncertain".
2. **Pilot**: label 100 to 300 images with two or more annotators; measure agreement; revise the guide where disagreement clusters.
3. **Agreement measures**: Cohen's kappa (two annotators) or Fleiss' kappa (more) for class labels; mean IoU between annotators for boxes and masks; distance normalised by object scale for keypoints.
4. **Gold set**: a reviewed subset inserted blindly into annotation batches to track annotator accuracy over time.
5. **Model-assisted review**: after a first model exists, review the highest-loss and highest-confidence-disagreement samples; many are label errors.
6. **Versioning**: version label sets and the guide together; record which guide version produced each label.

Label noise budget: if inter-annotator agreement is low for a class, the model's ceiling on that class is low too; fix definitions before buying more labels.

## Dataset construction checklist
- [ ] Sources, licences and consent recorded per image source.
- [ ] Perceptual-hash deduplication before splitting; near-duplicate threshold documented.
- [ ] Splits grouped by camera, site, patient, session or time.
- [ ] Class counts per split, object-size distribution and image-condition distribution reported.
- [ ] Known gaps (night, rain, rare classes, demographics) documented on the dataset card.
- [ ] EXIF metadata (including GPS) stripped from stored training copies unless needed and approved.

## Augmentation catalogue
| Augmentation | Helps with | Do not use when |
|---|---|---|
| Random resized crop | Scale and framing variation | Object may be cropped out entirely; tiny objects |
| Horizontal flip | Mirror-invariant scenes | Text, signs, handedness, laterality-sensitive medical labels |
| Vertical flip, rotation 90 | Aerial, satellite, microscopy | Scenes with gravity orientation |
| Small rotation and affine | Camera tilt | Large angles distort boxes (axis-aligned boxes grow) |
| Colour jitter, photometric distortion | Lighting and sensor differences | Colour is the label (ripeness, staining) |
| Blur, noise, JPEG compression | Low-quality cameras, compression | Fine texture is the signal and deployment is high quality |
| Cutout or random erasing | Occlusion robustness | Erasing removes the only discriminative part |
| Mosaic and mix-based methods | Detection with small datasets | Must handle boxes and labels carefully; check training stability |

Rules: transform targets together with images; validate a grid of augmented samples with targets drawn on them before training; keep evaluation transforms deterministic.

## Fine-tuning and augmentation code
Fine-tuning a torchvision backbone with its matching transforms (the `weights=` enum API needs torchvision 0.13 or later and `transforms.v2` is stable from 0.17; verify against the installed version):
```python
import torch
from torch import nn
from torchvision.models import resnet50, ResNet50_Weights

weights = ResNet50_Weights.DEFAULT
model = resnet50(weights=weights)
eval_tf = weights.transforms()          # resize, crop, scale and normalise as in pretraining
model.fc = nn.Linear(model.fc.in_features, num_classes)

for p in model.parameters():            # linear probe first
    p.requires_grad = False
for p in model.fc.parameters():
    p.requires_grad = True

# later, full fine-tune with discriminative learning rates
for p in model.parameters():
    p.requires_grad = True
optimizer = torch.optim.AdamW([
    {"params": [p for n, p in model.named_parameters() if not n.startswith("fc.")], "lr": 1e-4},
    {"params": model.fc.parameters(), "lr": 1e-3},
], weight_decay=0.05)
```

Training augmentation that keeps boxes consistent (torchvision transforms v2):
```python
import torch
from torchvision.transforms import v2

train_tf = v2.Compose([
    v2.ToImage(),
    v2.RandomPhotometricDistort(p=0.5),
    v2.RandomHorizontalFlip(p=0.5),      # remove for text or left/right-specific classes
    v2.RandomResizedCrop(size=(640, 640), scale=(0.5, 1.0), antialias=True),
    v2.SanitizeBoundingBoxes(),          # drop boxes that became degenerate
    v2.ToDtype(torch.float32, scale=True),
])
# pass targets as tv_tensors.BoundingBoxes(format="XYXY", canvas_size=(H, W)) so they are transformed too
```

## Preprocessing parity checklist
- [ ] Decode library and version the same in training and serving (decoders can differ slightly).
- [ ] EXIF orientation handled identically.
- [ ] Colour order RGB everywhere, converted explicitly when using OpenCV.
- [ ] Resize policy (stretch, crop, letterbox), target size, interpolation and antialias identical.
- [ ] Value scaling (divide by 255) and normalisation mean and standard deviation identical.
- [ ] Tensor layout and dtype identical; batch dimension present.
- [ ] Post-processing (score threshold, NMS IoU, class mapping, box coordinate transform back to original image) identical.
- [ ] Golden test: a fixed set of raw images with expected outputs checked in CI for both paths.

Letterbox coordinate mapping (back to original image) for scale s and padding (pad_x, pad_y):
```python
def unletterbox(boxes_xyxy, scale, pad_x, pad_y):
    boxes = boxes_xyxy.clone()
    boxes[:, [0, 2]] = (boxes[:, [0, 2]] - pad_x) / scale
    boxes[:, [1, 3]] = (boxes[:, [1, 3]] - pad_y) / scale
    return boxes
```

## Resolution, latency and accuracy trade-offs
- Convolutional cost scales roughly with the number of input pixels; halving each side cuts compute to about a quarter. Vision transformers with global attention scale worse with patch count.
- Small objects lose pixels first. Before reducing resolution, compute the smallest object size in pixels at the target resolution and check AP for small objects.
- For high-resolution frames with small objects, tiling (with overlap and cross-tile NMS) can beat downscaling at the cost of more inferences.
- Video: run detection every N frames and track in between; measure end-to-end latency including decode, preprocessing and post-processing, not just model time.

## Edge deployment procedure
1. Fix the target device, runtime and precision; obtain the device's supported operator set.
2. Export the model (see `model-serving-inference`) and verify numerical parity against the training framework on a golden set.
3. Quantise only after establishing the float baseline; use representative calibration images from deployment conditions.
4. Re-run the full evaluation (per class, per size, per condition) on the exported, quantised model.
5. Measure p50 and p95 latency, peak memory, power or thermal throttling under sustained load on the device.
6. Plan model update mechanics: versioning, rollback, and how labelled feedback returns from the field.

## Bias and privacy
- Representation: audit how well groups, regions, skin tones, ages, environments and equipment types are represented relative to the deployment population, where lawful and with appropriate consent.
- Outcome disparity: compare error rates across those groups; similar overall accuracy can hide large gaps.
- Privacy by design: blur or crop faces and plates when identity is not needed; minimise retention; restrict raw image access; log predictions without raw images when possible.
- Purpose limitation: images collected for one purpose (quality inspection) should not silently be reused for another (worker monitoring) without review.

## Troubleshooting
- Good validation, poor production: compare production input statistics (brightness histogram, resolution, aspect ratio, compression level, channel means) with training; sample and inspect production images; check preprocessing parity.
- Detector misses small objects: check anchor or stride suitability, input resolution, tiling for large frames, and AP for small objects.
- Many duplicate boxes: NMS threshold too high, or class-agnostic NMS needed.
- Segmentation boundaries blurry: loss dominated by interior pixels; add Dice or boundary-aware loss, check mask resizing uses nearest-neighbour interpolation.
- Fine-tuning makes things worse than a linear probe: learning rate too high for the backbone, BatchNorm statistics disrupted by small batches; lower backbone LR or freeze BatchNorm.
