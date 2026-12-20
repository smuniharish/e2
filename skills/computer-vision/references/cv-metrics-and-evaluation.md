# Vision metrics and evaluation

How to compute and report vision metrics so that numbers are comparable, honest and tied to the decision the model supports.

Freshness: verify evaluator behaviour (area ranges, maximum detections, crowd handling) against the documentation of the evaluation library actually used; last reviewed 2026-12.

## Classification
| Metric | Formula / definition | Use when | Pitfall |
|---|---|---|---|
| Accuracy | correct / total | Balanced classes, symmetric costs | Dominated by majority class |
| Balanced accuracy | mean of per-class recall | Imbalanced classes | Ignores precision |
| Precision, recall, F1 per class | TP/(TP+FP), TP/(TP+FN), harmonic mean | Any imbalance or asymmetric cost | Must state the threshold |
| Macro-F1 | unweighted mean of per-class F1 | Every class matters equally | Noisy for very rare classes |
| Top-k accuracy | true label within k best | Human chooses from suggestions | Overstates automated performance |
| Log loss, Brier score | proper scoring rules on probabilities | Scores feed downstream decisions | Need calibrated outputs |
| Expected calibration error | binned gap between confidence and accuracy | Thresholded automation | Depends on binning; show a reliability diagram |

Multi-label classification: compute per-label precision/recall at a per-label threshold, then micro- and macro-average; report subset accuracy only if exact sets matter.

## Detection
### Matching procedure (per image, per class)
1. Sort predictions by score descending.
2. For each prediction, find the unmatched ground-truth box with the highest IoU.
3. If that IoU is at or above the threshold, mark TP and mark the ground truth as matched; otherwise FP.
4. Unmatched ground truths are FN.
5. Sweep the score threshold to obtain the precision-recall curve.

### Average precision
- AP is the area under the precision-recall curve after making precision monotonically non-increasing (precision at recall r becomes the maximum precision at any recall at or above r).
- COCO-style evaluation samples recall at 101 points and averages AP over IoU thresholds 0.50, 0.55, ..., 0.95, then over classes; it also reports AP50, AP75 and AP for small, medium and large objects, and limits detections per image.
- Older VOC-style evaluation uses AP at IoU 0.5 only; numbers are not comparable with COCO-style mAP.
- Always state: IoU thresholds, area ranges, max detections, whether "crowd" or "ignore" regions are excluded, and the evaluator version.

### Operational detection metrics
- Recall at a fixed false positives per image (or per hour of video) for alerting.
- Precision at the deployed score threshold after NMS, per class.
- Counting error (mean absolute error of counts) when the product reports counts.
- Localisation error distribution (IoU histogram of TPs) when measurements depend on box accuracy.

## Segmentation
- Per-class IoU and mean IoU across classes (exclude or report separately an "ignore" label).
- Dice per class; preferred in medical segmentation of small structures; relation Dice = 2 IoU / (1 + IoU).
- Pixel accuracy is dominated by background and rarely informative alone.
- Boundary quality: boundary F-score or Hausdorff-type distances when edges matter clinically or for measurement.
- Instance segmentation: mask AP with the same matching procedure as detection using mask IoU.
- Resize predicted masks back to original resolution with nearest-neighbour interpolation before scoring at original size.

## Keypoints
- Percentage of correct keypoints within a distance threshold normalised by object scale (for example torso or bounding-box size).
- Object keypoint similarity-based AP for multi-person settings; report per-keypoint accuracy to find weak landmarks.
- Define how invisible or occluded keypoints are scored.

## OCR and document extraction
- Character error rate and word error rate via edit distance after documented normalisation (Unicode normalisation, whitespace, case policy).
- Field-level exact match and normalised match for structured extraction (dates, amounts).
- Detection recall for text regions separately from recognition accuracy, so failures can be attributed.

## Uncertainty and comparison
- Bootstrap over images (not over boxes or pixels, which are correlated within an image): resample images with replacement 1000 or more times, recompute the metric, report the 2.5th and 97.5th percentiles.
- To compare two models, bootstrap the paired difference on the same resampled images; a confidence interval excluding zero supports a real difference.
- Small test sets yield wide intervals; state the number of images and instances per class.

## Distribution-shift protocol
1. **In-distribution test**: same sources as training, disjoint acquisition groups.
2. **Held-out domain**: a site, camera, season or time period absent from training.
3. **Synthetic corruptions**: Gaussian noise, motion and defocus blur, JPEG compression, brightness and contrast changes, fog or rain if relevant; several severities each.
4. **Shortcut probes**: background replacement, cropping out context, removing watermarks or rulers, masking the object to see if predictions persist.
5. **Report**: metric per condition, relative drop from in-distribution, and per-class drops; flag any class whose drop exceeds the agreed tolerance.

## Slice reporting template
| Slice | Images | Instances | Primary metric | 95% CI | Delta vs overall |
|---|---|---|---|---|---|
| Overall | | | | | |
| Camera A / B / C | | | | | |
| Day / night | | | | | |
| Small / medium / large objects | | | | | |
| Held-out site | | | | | |
| Demographic group (where lawful) | | | | | |

## Threshold selection
- Choose score thresholds on validation data to satisfy the business constraint (for example precision at least 0.95 for automatic action) and confirm once on test data.
- When classes have different costs, use per-class thresholds.
- Re-select thresholds after any change to the model, preprocessing, quantisation or NMS settings.

## Code helpers
IoU and Dice for masks (binary tensors):
```python
import torch

def iou_and_dice(pred: torch.Tensor, target: torch.Tensor, eps: float = 1e-7):
    pred, target = pred.bool(), target.bool()
    inter = (pred & target).sum().float()
    union = (pred | target).sum().float()
    iou = (inter + eps) / (union + eps)
    dice = (2 * inter + eps) / (pred.sum() + target.sum() + eps)
    return iou.item(), dice.item()
```
Box IoU is available as `torchvision.ops.box_iou(boxes1, boxes2)` for XYXY boxes; non-maximum suppression as `torchvision.ops.nms(boxes, scores, iou_threshold)`.

Class-balanced sampling:
```python
from collections import Counter
from torch.utils.data import WeightedRandomSampler
counts = Counter(train_labels)
weights = [1.0 / counts[y] for y in train_labels]
sampler = WeightedRandomSampler(weights, num_samples=len(weights), replacement=True)
```
