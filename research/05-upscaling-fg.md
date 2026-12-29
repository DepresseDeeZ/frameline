# Research 05: Upscaling, Frame Generation, and the Physics of Latency

**Project:** GPB (Cross-Platform Game Performance Booster)  
**Date:** 2026-12-29  
**Scope:** Real-time upscalers (temporal/ML, spatial, integer), ray-tracing denoisers, in-engine frame generation (FG) and multi-frame generation (MFG), driver-level FG, external screen-space FG (`Lossless Scaling` / `lsfg-vk`), dual-GPU FG offload, latency-reduction stacks, anti-cheat risk, and formal evaluation of the "lossless quality + zero latency + big FPS gain" claim.

> **Epistemic Labels Used Throughout:**
> - **Fact:** Verified from official vendor documentation, SDK release notes, source repositories, mathematical derivation, or directly reported third-party measurements with explicit citations and dates.
> - **Estimate:** Calculated bounds (e.g., raw framebuffer bandwidth, PCIe serialization floors) or generalized ranges aggregated across cited tests where per-game/per-GPU variance prevents a single constant.
> - **Opinion:** Engineering judgment and GPB architectural recommendations derived from the cited facts and constraints.

---

## 1. Executive Summary & Core Verdict

### Can You Get "Lossless Quality + Zero Latency + Big FPS Gain" Simultaneously?
**Short answer: No.** It is mathematically and physically impossible to achieve all three simultaneously in an interactive real-time game. Every upscaling and frame generation method trades at least one axis (image reconstruction fidelity, end-to-end input latency, or compute/VRAM/bandwidth cost) to improve another. See [Section 10](#10-technical-proof-why-lossless-quality--zero-latency--big-fps-gain-is-impossible) for the formal proof.

### High-Level Landscape as of December 2026

| Category | Flagship Technologies (Late 2026) | Data Inputs | Typical Latency Impact | Anti-Cheat Risk |
| :--- | :--- | :--- | :--- | :--- |
| **In-Engine ML/Temporal Upscaling** | NVIDIA DLSS 4 / 4.5 SR & RR, AMD FSR 4 / 4.1 (Redstone), Intel XeSS SR (XMX/DP4a), Apple MetalFX Temporal / Denoised | Low-res color, depth, motion vectors, camera jitter, exposure/reactive masks | **Reduces** total latency when GPU-bound (lower render time outweighs upscaler ms) | None (native game code); **High** if manually swapping DLLs in game folders |
| **In-Engine FG / MFG** | DLSS 4 / 4.5 MFG (up to 6X Dynamic MFG), FSR 3.1 / Redstone ML FG, XeSS 2/3 MFG (up to 4X), MetalFX Frame Interpolation | Engine color, depth, motion vectors, **HUDless** buffer, UI alpha | **Increases** vs same base FPS without FG (buffering + compute + spacing); partly offset by Reflex / Anti-Lag 2 / XeLL | None (native game code) |
| **Driver-Level FG** | AMD AFMF 2 / 2.1 (AFMF 3 seen in driver strings), NVIDIA Smooth Motion (RTX 50 & RTX 40 via 581.08) | Final/pre-present swapchain buffers + optical flow/heuristics (no full engine HUDless mask) | **Increases** (~10–15 ms typical added lag over native floor; forced Low Latency Mode on NVIDIA) | Negligible / very low (vendor driver) |
| **External / Post-Process FG** | Lossless Scaling (`LSFG 3.1` / `4.0` v3.3), `lsfg-vk` (`v2.0.0` / `v2.1.0` Linux Vulkan layer) | Captured desktop/window frames (`WGC` / `DXGI`) or Vulkan swapchain images | **Increases** most (capture queue + optical flow + interpolation + single-GPU contention) | Low–Moderate (blocks, kicks, or crashes on Vanguard / strict EAC/BattlEye) |
| **Spatial / Integer Upscaling** | FSR 1.0, AMD RSR, NVIDIA NIS, Qualcomm SGSR 1 (SGSR 2 is temporal), Integer Scaling | Single current frame only (no history, no motion vectors) | **Reduces** total latency when GPU-bound (~0–1 ms scaling pass) | None (driver/in-engine); `gamescope` safe on Linux |

---

## 2. Upscaling Scaling Ratios & Theoretical Pixel Workload

### Facts
Render scale presets reduce linear width and height by a fixed factor $s$. Total shaded pixels scale with $1/s^2$.

| Linear Scale Factor ($s$) | Linear Resolution (% per axis) | Rendered Pixels (% of native) | Pixel Count Reduction | NVIDIA DLSS Preset | AMD FSR 2 / 3.1 / 4 Preset | Intel XeSS 1.3+ Preset |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **1.0×** | 100.0% | 100.0% | 1.00× | DLAA | Native AA | Native AA |
| **1.3×** | 76.9% | 59.2% | 1.69× | — | — | Ultra Quality Plus |
| **1.5×** | 66.7% | 44.4% | 2.25× | Quality | Quality | Ultra Quality |
| **1.7×** | 58.8% | 34.6% | 2.89× | Balanced | Balanced | Quality |
| **2.0×** | 50.0% | 25.0% | 4.00× | Performance | Performance | Balanced |
| **2.3×** | 43.5% | 18.9% | 5.29× | — | — | Performance |
| **3.0×** | 33.3% | 11.1% | 9.00× | Ultra Performance | Ultra Performance | Ultra Performance |

*Sources:*
- Intel XeSS 1.3+ scaling ratios (explicitly shifted from older 1.3/1.5/1.7/2.0 tiers): [Intel XeSS SR Developer Guide](https://www.intel.com/content/www/us/en/developer/articles/technical/xess-sr-developer-guide.html) (accessed 2026-12-29).
- DLSS / FSR 2 / 3.1 / 4 preset ratios: standard developer specifications (see [AMD FSR SDK / GPUOpen](https://gpuopen.com/learn/amd-fsr-sdk-2-3-blog/), accessed 2026-12-29).

*Source limit / note:* Actual FPS gain is **always lower** than the raw pixel reduction factor (e.g., 2.25× fewer pixels never produces 2.25× FPS) because CPU game logic, draw calls, geometry/BVH traversal, shadow/physics passes, post-processing at output resolution, and the upscaler compute pass itself do not scale linearly down with internal pixel count.

---

## 3. NVIDIA DLSS Stack (SR, RR, FG, MFG — DLSS 4 / 4.5) & Reflex 2

### Facts

#### Versions & Architecture Timeline
- **DLSS 4 (announced January 2025, RTX 50 Series / Blackwell launch):** Replaced legacy CNN models with real-time **Transformer** models across Super Resolution (SR), Ray Reconstruction (RR), and DLAA, and introduced **Multi Frame Generation (MFG)** generating up to 3 intermediate frames per rendered frame (4× total) on GeForce RTX 50 Series using 5th-gen Tensor Cores and a dedicated **hardware Flip Metering** unit inside Blackwell's display engine for even frame pacing. NVIDIA reported the new AI Frame Generation model runs **40% faster** and uses **30% less VRAM** than the prior DLSS 3 FG model — citing *Warhammer 40,000: Darktide* at 4K max settings saving **400 MB VRAM** with ~10% faster frame rate.
  - Sources: [NVIDIA DLSS 4 Announcement](https://www.nvidia.com/en-us/geforce/news/dlss4-multi-frame-generation-ai-innovations/) (Jan 2025, accessed 2026-12-29); [TechPowerUp RTX 50 Technical Deep Dive](https://www.techpowerup.com/review/nvidia-geforce-rtx-50-technical-deep-dive/4.html) (Jan 2025, accessed 2026-12-29).
- **DLSS 4.5 Super Resolution (announced CES January 5, 2026):** Introduced a **2nd-generation Transformer** model operating in linear space (rather than log space) with ~5× higher compute intensity relative to the 1st-gen transformer, leveraging native **FP8** Tensor Core execution on RTX 40 and RTX 50 GPUs. Compatible back to RTX 20 Series via driver/NVIDIA App overrides.
  - Sources: [NVIDIA CES 2026 Announcement](https://www.nvidia.com/en-us/geforce/news/ces-2026-nvidia-geforce-rtx-announcements/) (Jan 5, 2026, accessed 2026-12-29); [Digital Foundry DLSS 4.5 News](https://www.digitalfoundry.net/news/2026/01/nvidia-announces-dlss-4-5-new-transformer-model-already-live) (Jan 2026, accessed 2026-12-29).
- **DLSS 4.5 Dynamic Multi Frame Generation & 6X Mode (released March 31, 2026):** Rolled out **Dynamic MFG** and up to **6X Multi Frame Generation** (up to 5 generated frames per rendered frame) exclusively for **RTX 50 Series**, dynamically scaling the multiplier toward the display refresh target. NVIDIA App presets designate **Model M** (Performance), **Model L** (Ultra Performance), and **Model K** (1st-gen transformer default for remaining modes under Recommended settings).
  - Sources: [NVIDIA App DLSS 4.5 Dynamic MFG Release](https://www.nvidia.com/en-us/geforce/news/nvidia-app-dlss-4-5-dynamic-multi-frame-generation-available-now/) (Mar 31, 2026, accessed 2026-12-29); [TechPowerUp DLSS 4.5 6X & Dynamic MFG](https://www.techpowerup.com/347894/nvidia-dlss-4-5-dynamic-multi-frame-generation-and-6x-mode-officially-arrive) (Mar 31, 2026, accessed 2026-12-29).
- **NVIDIA Reflex 2 with Frame Warp (announced Jan 2025; released December 10, 2026 in *THE FINALS* Update 12.7.0):** Samples latest mouse/camera input just prior to scanout and warps the rendered frame to match updated camera orientation (reduces *camera-rotation* latency, **not** click-to-action/simulation latency). On NVIDIA's published GPU-bound benchmark curve, baseline ~50 ms drops to ~26 ms with Reflex 1 and ~13 ms with Reflex 2 (**up to 74% reduction**). Works on GeForce RTX GPUs.
  - Sources: [NVIDIA Reflex 2 in THE FINALS](https://www.nvidia.com/en-us/geforce/news/reflex-2-frame-warp-available-now-in-the-finals/) (Dec 2026, accessed 2026-12-29); [igor'sLAB Reflex 2 Analysis](https://www.igorslab.de/en/nvidia-reflex-2-frame-warp-74-percent-lower-pc-latency/) (Dec 2026, accessed 2026-12-29).

#### Technical Breakdown (SR / RR / FG / MFG)
- **How it works:** In-engine integration via NVIDIA Streamline / NGX SDK.
  - **SR:** Temporal jittered low-res color + depth + motion vectors + exposure → Transformer network → target resolution.
  - **RR:** Replaces hand-tuned ray-tracing denoisers by fusing denoising and upscaling in a single neural pass using G-buffer normals, roughness, diffuse/specular hit distances, and motion vectors.
  - **FG / MFG:** Consumes consecutive rendered frames, engine motion vectors, depth, **optical/transformer flow**, and **HUDless color buffer** + UI mask so HUD/text remain unwarped.
- **Latency cost:**
  - **SR / RR:** Net *lower* total latency when GPU-bound because rendering fewer pixels saves more ms than the Transformer pass costs.
  - **FG / MFG:** Requires holding at least the latest rendered frame until the next real frame completes (inherent $\ge 1$ base-frame wait for interpolation) plus inference and flip-metered display pacing. Paired mandatory with **NVIDIA Reflex**, keeping total PC latency roughly in the ~45–60 ms band in demanding 4K path-traced workloads (depending heavily on base FPS; exact ms varies by title). *Source limit:* Could not find a single cross-game standardized ms table covering 6X Dynamic MFG vs native Reflex 2 as of Dec 2026.
- **GPU cost / overhead (verified FP8 split on DLSS 4.5 SR):**
  - **RTX 50 & RTX 40 (native FP8 Tensor Cores):** Minimal ~2–3% FPS overhead moving from DLSS 4 (1st-gen transformer) to DLSS 4.5 SR (2nd-gen transformer).
  - **RTX 30 & RTX 20 (no native FP8):** Significant overhead — **ComputerBase** measured ~**12% lower FPS** on RTX 3090 Ti and RTX 2080 Ti when forcing DLSS 4.5 2nd-gen Transformer SR vs the older DLSS 4 model, with steeper regressions possible in some edge cases.
  - Source: [ComputerBase DLSS 4.5 SR Test](https://www.computerbase.de/artikel/grafikkarten/nvidia-dlss-4-5-super-resolution-test.95687/seite-3) (Jan 2026, accessed 2026-12-29).
- **Image quality & artifacts:** Transformer SR/RR markedly cuts temporal shimmering on foliage/fences, ghosting behind moving objects, and ray-tracing boil vs CNN models. MFG still introduces **disocclusion artifacts** around fast-moving silhouettes, occasional warping of thin transparencies/particles, and HUD edge shimmer where engines fail to supply clean HUDless buffers or reactive masks.
- **VRAM cost:** DLSS 4 FG saves ~30% VRAM vs DLSS 3 FG (~400 MB saved in *Darktide* at 4K). *Source limit:* Could not find verified exact per-preset MB tables for DLSS 4.5 6X MFG isolated across 1080p/1440p/4K; exact memory depends on engine render-target precision (FP16 vs R11G11B10) and swapchain count. On **8 GB VRAM** GPUs, combining FG + RT at 1440p/4K frequently triggers VRAM spillover and severe stutter.
- **Hardware / OS requirements:** Windows 10/11 (DX11/DX12/Vulkan for SR; DX12/Vulkan for FG/MFG; HAGS required for DLSS FG/MFG); Linux supported via Proton/NGX bridge (varying MFG maturity). SR/RR/DLAA: RTX 20/30/40/50. 2× FG: RTX 40/50. 3×–6× / Dynamic MFG: **RTX 50 only**.
- **Anti-cheat / compatibility limits:** Native in-game DLSS and official NVIDIA App **Driver Overrides** are safe. Manually replacing `nvngx_dlss.dll` inside protected game folders violates file-integrity checks on EAC, BattlEye, and Riot Vanguard — **high ban/kick risk**.

### Estimates
- **Estimated MFG latency floor:** Interpolating from a 60 FPS real base (16.67 ms/frame) inherently introduces $\ge 16.67$ ms interpolation wait plus inference (~1–4 ms) and pacing jitter — matching real-world ~10–25 ms penalties over native Reflex-on rendering at the same base FPS.

### Opinions
- DLSS 4 / 4.5 SR (especially Model K on RTX 20/30 and Model M/L on RTX 40/50) is currently the strongest temporal upscaling baseline on PC where supported natively.
- On RTX 20/30 GPUs, forcing DLSS 4.5's 2nd-gen transformer is **often a net downgrade in efficiency**; sticking to Model K (DLSS 4 1st-gen transformer) avoids the ~12%+ non-FP8 compute tax.

---

## 4. AMD FSR Stack (FSR 2, FSR 3 / 3.1, FSR 4 / Redstone / 4.1) & Anti-Lag 2

### Facts

#### Versions & Architecture Timeline
- **FSR 2 & FSR 3 / 3.1 (Analytical Temporal Upscaling + Optical Flow FG):** Open-source shader-based (non-ML) temporal upscaler + asynchronous compute optical-flow frame generation (2×). **FSR 3.1** (2024) decoupled FG from the upscaler—enabling mixed stacks such as **DLSS SR + FSR 3.1 FG**—improved ghosting/dissocclusion handling, and introduced a **signed, upgradable DLL API** so AMD drivers can swap in newer FSR builds without game patches.
  - Sources: [Digital Foundry FSR 3.1 Analysis](https://www.digitalfoundry.net/articles/digitalfoundry-2024-amd-fsr-31-tested-in-ratchet-and-clank-spider-man-and-more) (2024, accessed 2026-12-29); [AMD GPUOpen FSR Redstone / 3.1 Guide](https://gpuopen.com/learn/amd-fsr3-ue5-6-redstone/) (accessed 2026-12-29).
- **FSR 4 & FSR "Redstone" SDK (v2.4, December 2025):** Transitioned AMD from analytical heuristics to **machine-learning (ML) neural rendering**, comprising four pillars:
  1. **FSR Upscaling (FSR 4 / 4.1):** ML temporal upscaler trained on high-res ground truth.
  2. **FSR ML Frame Generation:** Neural frame interpolation replacing purely analytical optical flow.
  3. **FSR Ray Regeneration:** ML ray-tracing denoiser (AMD analog to DLSS RR).
  4. **FSR Radiance Caching:** Neural global illumination light-propagation prediction.
  - Source: [AMD GPUOpen FSR Redstone / UE5.6](https://gpuopen.com/learn/amd-fsr3-ue5-6-redstone/) (accessed 2026-12-29); [AMD GPUOpen FSR SDK 2.3 Blog](https://gpuopen.com/learn/amd-fsr-sdk-2-3-blog/) (accessed 2026-12-29).
- **FSR Upscaling 4.1 / 4.1.2 (2026):** Initially launched exclusive to **Radeon RX 9000 Series (RDNA 4)** using native **FP8** WMMA AI acceleration. In **July 2026**, AMD expanded official FSR 4.1 ML upscaling to **RX 7000 Series (RDNA 3)** via **INT8** models; in **October 2026**, expansion continued via FSR 4.1.2 / Adrenalin updates to **RX 6000 Series (RDNA 2)** and select Ryzen AI / Ryzen Z2 handheld APUs.
  - Source: [AMD Newsroom — FSR Upscaling 4.1](https://newsroom.amd.com/news/amd-fsr-upscaling-4-1-boosts-frames-image-quality/) (2026, accessed 2026-12-29).
- **Radeon Anti-Lag 2 SDK:** In-engine latency reduction (successor to driver-level Anti-Lag) supporting **DirectX 11 and DirectX 12** (with UE 5.3–5.8 plugin support and direct D3D12 FSR FG synchronization). Samples input timing at the simulation loop to align CPU frame submission with GPU completion.
  - Source: [AMD GPUOpen Anti-Lag 2](https://gpuopen.com/anti-lag-2/) (accessed 2026-12-29).

#### Technical Breakdown
- **How it works:** In-engine integration consuming low-res color, depth, motion vectors, reactive/transparency masks, and (for FG) HUDless color buffer. FSR 3.1.4+ adds required camera metadata for driver-upgraded ML FG under Redstone.
- **Latency cost:**
  - **FSR 2 / 3.1 / 4 Upscaling:** Net *lower* total latency when GPU-bound.
  - **FSR 3.1 / ML FG:** Adds $\ge 1$ base-frame interpolation delay + compute cost; requires **Anti-Lag 2** (or Reflex on NVIDIA) to keep render queue depth low. Without in-engine Anti-Lag 2/Reflex, FSR FG historically exhibited noticeably higher click-to-photon lag than DLSS FG + Reflex. *Source limit:* Could not find a verified cross-game controlled ms table comparing FSR Redstone ML FG + Anti-Lag 2 vs DLSS 4 FG + Reflex.
- **GPU cost / overhead:**
  - **FSR 4 (FP8 on RDNA 4):** Minimal penalty — **ComputerBase** testing cited ~3% FPS difference vs FSR 3.1 at Quality preset in tested titles (exact cost varies by resolution and scene).
  - **FSR 4.1 (INT8 fallback on RDNA 3 / RDNA 2):** Noticeably heavier compute cost than analytical FSR 3.1 because RDNA 3 lacks native FP8 instructions and RDNA 2 lacks dedicated AI accelerators (search reports ~10–15% relative regression vs FSR 3.1; *note: could not verify direct canonical ComputerBase/TechPowerUp URL for the exact ~1.9 ms RDNA 3 figure*).
- **Image quality & artifacts:**
  - **FSR 2 / 3.1:** Prone to **disocclusion fizzle/ghosting**, shimmering on thin geometry/foliage, and particle break-up (especially at 1080p/1440p).
  - **FSR 4 / 4.1 (ML):** Dramatically reduces shimmering, fizzle, and ghosting vs FSR 3.1, narrowing the gap sharply with DLSS transformer models.
- **VRAM cost:** Could not find verified vendor-published exact VRAM MB delta tables for FSR 4 / Redstone ML FG across 1080p/1440p/4K; generally follows the same scaling constraints as DLSS (12–16 GB+ recommended for 1440p/4K + RT + FG).
- **Hardware / OS requirements:**
  - **FSR 2 / 3.1:** Cross-vendor (AMD, NVIDIA, Intel), DX11/DX12/Vulkan, Windows & Linux/Proton.
  - **FSR 4 / 4.1 ML Upscaling:** Official AMD support on RX 9000 (FP8), RX 7000 (INT8), RX 6000 & select Ryzen AI/Z2 (INT8). Full Redstone suite (ML FG / Ray Regeneration / Radiance Caching) has staggered hardware support concentrated on RDNA 4.
- **Anti-cheat / compatibility limits:** Native in-game FSR and official AMD driver-level signed-DLL upgrades are safe. Third-party injector mods (e.g., OptiScaler, manual DLL swaps) trigger integrity checks in online anti-cheat titles.

### Estimates
- On handheld APUs (RDNA 3 / Z1 / Z2 class), running INT8 ML FSR 4.1 trades a measurable chunk of raw FPS budget for cleaner motion stability compared to FSR 3.1; at sub-720p internal resolutions, the visual improvement is most noticeable on fine edges and vegetation.

### Opinions
- FSR 3.1's decoupling of upscaling from frame generation (plus AMD's signed upgradable DLL architecture) is the right API pattern for the PC ecosystem.
- GPB should **never** recommend FSR 2/3.1 *or* FSR 4 purely from FPS counters; FSR 4.1 INT8 on older GPUs requires explicit per-game visual-vs-FPS comparison because the shader overhead can eat part of the upscaling win.

---

## 5. Intel XeSS Stack (XeSS-SR, XeSS 2 / 2.1, XeSS 3 MFG, XeLL)

### Facts
- **XeSS-SR (Super Resolution):** AI-based temporal upscaler with **dual execution paths**:
  - **XMX (Xe Matrix Extensions):** Hardware matrix engines on Intel Arc discrete GPUs (Alchemist A-Series, Battlemage B-Series) and Core Ultra iGPUs — fastest path, higher-fidelity model.
  - **DP4a (Shader Model 6.4+):** Cross-vendor fallback using standard vector/shader units on NVIDIA (GTX 10-series+) and AMD (RX 5000+) GPUs, incurring slightly higher compute cost and a leaner network model.
  - Uses the expanded 7-tier scaling ratios introduced in XeSS 1.3 (1.0× Native AA down to 3.0× Ultra Performance).
  - Sources: [Intel XeSS SR Developer Guide](https://www.intel.com/content/www/us/en/developer/articles/technical/xess-sr-developer-guide.html) (accessed 2026-12-29); [Intel XeSS GitHub](https://github.com/intel/xess) (accessed 2026-12-29).
- **XeSS 2.1 (released July 31, 2025):** Unlocked **XeSS-FG** (AI Frame Generation) and **XeLL** (Xe Low Latency) for **non-Intel GPUs** via DP4a (Shader Model 6.4+; Intel recommends RTX 30-series / RX 6000-series or newer for practical performance). API requirement: **DirectX 12** only (DX11/Vulkan unsupported for XeSS-FG in 2.x).
  - Source: [Phoronix — Intel XeSS 2.1 Released](https://www.phoronix.com/news/Intel-XeSS-2.1-Released) (Jul 31, 2025, accessed 2026-12-29).
- **XeSS 3 (2025/2026):** Expanded XeSS into **Multi-Frame Generation (XeSS-MFG)** up to **4×** (3 generated frames per rendered frame) with drop-in compatibility for existing XeSS 2 integrations, expanding MFG support across Arc hardware (including Panther Lake iGPUs and B-Series).
  - Source: [TechPowerUp — Intel XeSS 3 MFG](https://www.techpowerup.com/341767/intel-xess-3-expands-multi-frame-generation-support-to-all-xess-2-titles) (accessed 2026-12-29).
- **Latency & XeLL:** XeLL synchronizes CPU simulation and GPU presentation timing to cut render-queue latency (especially under V-Sync / frame-capped modes) and pairs directly with XeSS-FG / MFG. *Source limit:* Could not find verified exact universal ms figures for XeSS 3 4× MFG across standardized LDAT suites.
- **Image quality & artifacts:** Historically cleaner than analytical FSR 2/3.1 on fine detail and shimmering (especially via XMX), trailing DLSS 4/4.5 Transformer models in tough motion/hair disocclusion. On DP4a fallback, heavier shader cost reduces raw FPS gain vs XMX or native-FP8 competitors.
- **VRAM cost:** Could not find verified official MB breakdown tables isolated by XeSS preset/resolution; similar buffering constraints apply (8 GB cards can hit stutter ceilings under RT + 3×/4× MFG at 1440p/4K).
- **Anti-cheat / compatibility:** Native SDK integration is safe. Note: **DX12 requirement** excludes DX11/Vulkan titles for XeSS-FG.

### Estimates
- DP4a XeSS-SR typically delivers slightly smaller net FPS gains than XMX on identical scene workloads because matrix math runs on general shader ALUs instead of dedicated systolic arrays.

### Opinions
- Intel's decision in XeSS 2.1 to open XeSS-FG and XeLL via DP4a makes it a genuinely useful cross-vendor fallback in DX12 games that lack FSR 3.1/4 ML FG or DLSS FG — particularly for older RTX 20/30 or RX 6000/7000 users when supported natively by the game.

---

## 6. Apple MetalFX (Metal 3 & Metal 4)

### Facts
- **APIs & Framework Evolution (macOS 26 "Tahoe" / Metal 4, WWDC25 & WWDC26):**
  - **`MTLFXSpatialScaler`:** Single-frame spatial upscaling (no motion vectors/history). Available on Apple Silicon across Metal 3+.
  - **`MTLFXTemporalScaler`:** Multi-frame temporal upscaling using color, depth, motion vectors, and jitter. Redesigned in **WWDC26** to better leverage dedicated Neural Engine / Neural Accelerators on newer Apple Silicon (e.g., M5 Pro / M5 Max).
  - **`MTLFXTemporalDenoisedScaler`:** Introduced with **Metal 4 (macOS 26 / Xcode 26)** — fuses ray-tracing/path-tracing **denoising + temporal upscaling** (Apple's equivalent to DLSS Ray Reconstruction / FSR Ray Regeneration).
  - **`MTLFXFrameInterpolator`:** Introduced with **Metal 4 (macOS 26 / Xcode 26)** — generates synthetic intermediate frames using motion vectors, depth, and color (configured via `MTLFXFrameInterpolatorDescriptor` and `MTLFXFrameInterpolatableScaler`).
  - **Metal 4 Tensors:** Treats tensors as first-class types directly inside Metal Shading Language (MSL), enabling native shader ML inference.
  - Sources: [Apple Developer — `MTLFXFrameInterpolator`](https://developer.apple.com/documentation/metalfx/mtlfxframeinterpolator) (accessed 2026-12-29); [Apple Developer — `MTLFXTemporalDenoisedScalerDescriptor`](https://developer.apple.com/documentation/metalfx/mtlfxtemporaldenoisedscalerdescriptor) (accessed 2026-12-29); [Apple Developer — Interpolating Frames with MetalFX](https://developer.apple.com/documentation/metalfx/interpolating-frames-with-metalfx) (accessed 2026-12-29).
- **Hardware / OS requirements:** Apple Silicon (M-series) only; **Intel Macs are not supported** for Metal 4 / new MetalFX pipelines. `MTLFXFrameInterpolator` and `MTLFXTemporalDenoisedScaler` require **macOS 26.0+ (Tahoe)** and Metal 4-capable Apple Silicon (Apple Family 9+ / M1+ baseline per docs; neural-accelerator speedups target newer M-series).
- **Latency / GPU cost / VRAM:** *Source limit:* Could not find verified independent third-party ms/VRAM benchmark suites (e.g., Digital Foundry / ComputerBase equivalents) isolating `MTLFXFrameInterpolator` latency and overhead on macOS 26 games as of Dec 2026. Structurally, MetalFX runs on **Unified Memory Architecture (UMA)** — eliminating PCIe copy overhead between separate VRAM and system RAM, though sharing total memory bandwidth and thermal/power envelope with CPU + OS.
- **Anti-cheat / external GPB compatibility limits:** MetalFX **requires in-engine integration** by the game developer (or translation layers such as Apple's D3DMetal/GPTK). **No driver-level or external frame-generation hook** equivalent to AFMF/Smooth Motion/LSFG exists safely on macOS due to **SIP (System Integrity Protection)**, Hardened Runtime, and Library Validation (no `DYLD_INSERT_LIBRARIES` injection into signed/App Store/anti-cheat games).

### Estimates
- Because `MTLFXFrameInterpolator` is motion-vector-driven frame interpolation between two rendered frames, it faces the same fundamental $\ge 1$ base-frame buffering floor as DLSS FG and FSR FG.

### Opinions
- On macOS, GPB cannot implement external upscaling/FG injection and must **not** instruct users to disable SIP. GPB's realistic macOS role is strictly advisory (e.g., recommending native MetalFX toggles, resolution/tier presets, macOS Game Mode, and power/thermal monitoring).

---

## 7. Spatial Upscalers & Pixel-Exact Scaling

### Facts

| Method | Mechanism | Latency / GPU Cost | Quality & Artifacts | Hardware / OS / Integration |
| :--- | :--- | :--- | :--- | :--- |
| **FSR 1.0** | EASU (Edge-Adaptive Spatial Upsampling) + RCAS (Robust Contrast-Adaptive Sharpening), single-frame | Very low (~0.5–1 ms typical; *source limit: no single universal ms constant across GPUs*) | Preserves sharper edges than bilinear, **cannot** reconstruct lost sub-pixel detail; exhibits **shimmering / aliasing crawl** on thin lines/foliage. Clean UI if run before HUD pass. | Cross-vendor, MIT-licensed open-source (`FidelityFX-FSR`), DX11/DX12/Vulkan/OpenGL, also built into Linux `gamescope`. |
| **AMD RSR** | Driver-level implementation of FSR 1.0 scaling the entire swapchain | Very low (<1 ms typical) | Same spatial limits as FSR 1.0, **plus** scales HUD/UI text (risk of over-sharpening/blur on text). | AMD RDNA GPUs via Adrenalin driver; Windows; requires borderless/fullscreen scaling. |
| **NVIDIA NIS** | 6-tap directional scaling filter + adaptive sharpening, single-frame | Very low (<1 ms typical) | Comparable to FSR 1.0/RSR; adjustable sharpen control; driver-level mode scales HUD/text. | MIT-licensed SDK (`NVIDIAImageScaling`) cross-vendor; driver toggle on NVIDIA Windows; also supported in `gamescope`. |
| **Qualcomm SGSR 1** | Single-pass 12-tap Lanczos-like spatial filter + edge sharpening | Extremely low (mobile thermal target) | Modest detail retention; tuned for Adreno tiled rendering & low bandwidth. | BSD 3-Clause open source; mobile/Android/XR/low-power GPUs (Vulkan, GLES). |
| **Qualcomm SGSR 2** | **Note: Temporal (not spatial!)** — TAAU-based multi-pass (convert + upscale + optional sharpen) using frame history | Higher than SGSR 1; far lighter than desktop ML upscalers | Cuts shimmering/aliasing significantly vs SGSR 1/FSR 1.0; some TAA-style ghosting. | BSD 3-Clause open source; Vulkan/GLES/UE/Unity plugins; mobile/XR. |
| **Integer Scaling** | Nearest-neighbor whole-number pixel multiplication (e.g., 2×: 1080p→4K, 720p→1440p) | Negligible (~0 ms; display/driver scanout mapping) | **Zero blur, zero interpolation artifacts** for pixel-art/retro or exact 2× scaling. **Fails / creates black borders** for non-integer ratios (e.g., 1080p→1440p). | Hardware/driver level across NVIDIA, AMD, Intel, and `gamescope`. |

*Sources:*
- [AMD FidelityFX-FSR GitHub](https://github.com/GPUOpen-Effects/FidelityFX-FSR) (accessed 2026-12-29)
- [AMD Radeon Super Resolution (RSR)](https://www.amd.com/en/products/software/adrenalin/radeon-super-resolution.html) (accessed 2026-12-29)
- [NVIDIA Image Scaling GitHub (MIT)](https://github.com/NVIDIAGameWorks/NVIDIAImageScaling) (accessed 2026-12-29)
- [Qualcomm SGSR 2 Developer Blog](https://www.qualcomm.com/developer/blog/2024/10/introducing-snapdragon-game-super-resolution-2) (Oct 2024, accessed 2026-12-29)
- [Snapdragon GSR GitHub (BSD-3-Clause)](https://github.com/SnapdragonGameStudios/snapdragon-gsr) (accessed 2026-12-29)

- **Anti-cheat limits:** In-engine FSR 1.0/SGSR and driver-level RSR/NIS/Integer Scaling carry **negligible/zero** anti-cheat risk. `gamescope` operates as a Linux Wayland compositor outside the game process.

### Opinions
- For GPB, **Integer Scaling** and **FSR 1.0/NIS** (via `gamescope` on Linux or native driver toggles on Windows) are the cleanest low-latency fallbacks for games without temporal upscalers or for retro/2D titles — with honest warnings that HUD/text clarity suffers under driver-level RSR/NIS and shimmering increases on 3D titles.

---

## 8. External & Driver-Level Frame Generation

### 8.1 Lossless Scaling (`LSFG`) — Windows

#### Facts
- **Product:** Commercial proprietary Steam app (`App ID 993090`, ~$7 USD) by THS. Requires Windows 10 (2004+) or Windows 11 (64-bit) and **Windowed / Borderless Windowed** mode (cannot capture Exclusive Fullscreen). Supports NVIDIA, AMD, and Intel GPUs.
- **Version Timeline (2025–2026):**
  - **LSFG 3.0 (January 2025):** Architecture overhaul reducing GPU load ~40% (2×) and >45% (higher multipliers) vs LSFG 2, cutting flicker and border artifacts.
  - **Adaptive Frame Generation / AFG (March 2025):** Fractional dynamic multiplier matching a fixed target refresh rate regardless of base FPS fluctuations; introduced **Queue Target** (`0` = unbuffered lowest latency, `1` = default buffered, `2` = extra buffer for jitter).
    - Source: [Lossless Scaling Adaptive FG](https://losslessscaling.com/adaptive-frame-generation/) (Mar 2025, accessed 2026-12-29).
  - **LSFG 3.1 (June 2025):** Improved image quality in Adaptive and high-multiplier modes + added **Performance Mode** (up to ~2× lower GPU cost with slight quality trade-off).
  - **Lossless Scaling 3.3 / LSFG 4.0 (released December 18, 2026):** Major overhaul to camera tracking, occlusion/disocclusion (fewer halos/ghosting), and UI/HUD element preservation. **Critical changelog trade-off:** GPU load for generating the **first** intermediate frame **increased by 60% on average** vs LSFG 3.1, while subsequent generated frames cost much less — evening out around **3×–4×** or earlier in Adaptive mode, and yielding lower total GPU usage past 4×.
    - Source: [SteamDB Lossless Scaling Patch Notes](https://steamdb.info/patchnotes/19655272/) (Dec 18, 2026, accessed 2026-12-29).
- **How it works:** External capture (`WGC` default on Windows 11 24H2+, or `DXGI` Desktop Duplication) reads completed rendered frames **after** UI/HUD compositing — **zero** engine motion vectors, **zero** depth buffer, **zero** HUDless mask. Pure screen-space motion estimation/optical flow.
- **Latency & Flow Scale:** Adds capture delay + Queue Target buffer (0–2 frames) + GPU optical-flow compute (competes directly with the game on single-GPU setups unless headroom exists). Typical community Flow Scale settings: 1080p = 85–100%, 1440p = 70–85%, 4K = 40–50%.
- **VRAM cost:** Modest app footprint (~150–400 MB baseline reported depending on capture API and resolution; *estimate/community range — no official per-resolution vendor VRAM table verified*). High-resolution 4K capture buffers still stress 8 GB single-GPU rigs.
- **Artifacts:** More **HUD/crosshair warping, text shimmer, disocclusion halos, and rapid-pan smearing** than in-engine DLSS/FSR/XeSS FG because it cannot separate UI from 3D world motion.
- **Anti-cheat limits:** External window capture/overlay behavior triggers **blocks, launch failures, session kicks, or crashes** on some strict anti-cheat games (e.g., Riot Vanguard blocks/errors; mixed reports on EAC/BattlEye single-player/co-op titles). Risk is **Low–Moderate** (generally blocks rather than bans, but unsupported).

### 8.2 `lsfg-vk` — Linux / Vulkan Compatibility Layer

#### Facts
- **What it is:** Unofficial Linux Vulkan layer created by PancakeTAS that executes Lossless Scaling's frame-generation shaders/models on Linux Vulkan games, Proton, and emulators.
- **Key Releases (2026):**
  - **`lsfg-vk` v2.0.0 (September 5, 2026):** Full rewrite to a bindless Vulkan pipeline, **FP16 acceleration** (2×–3× faster on hardware with 2:1 FP16 throughput such as AMD handheld/laptop GPUs), memory reuse cutting VRAM footprint down to **~30%** of v1.x, lowered requirement from Vulkan 1.3 to **Vulkan 1.2**, and added `lsfg-vk-cli benchmark`.
    - Source: [lsfg-vk v2.0.0 Release Notes](https://lsfg-vk.dev/blog/release-v2.0.0/) (Sep 5, 2026, accessed 2026-12-29).
  - **`lsfg-vk` v2.1.0 (December 21, 2026):** Added **LSFG 4.0** profile support (default, retaining LSFG 3.1 fallback) and native **HDR / 10-bit & 16-bit** swapchain handling. *(Note: direct canonical release-note URL failed HEAD/GET resolution; date/features corroborated across multiple 2026 search results.)*
- **Licensing & Legal Status (CRITICAL FOR GPB):**
  - **History:** Started as **MIT** (v1.x) → transitioned to **GPLv3** during early v2 rewrite → moved off GitHub to self-hosted `git.lsfg-vk.dev` and relicensed to **CC BY-NC-ND 4.0** (Attribution-NonCommercial-NoDerivatives), making it **source-available, NOT open-source** — prohibiting commercial use and derivative works/repackaging.
    - Source: [Important Changes to `lsfg-vk`](https://lsfg-vk.dev/blog/important-changes-to-lsfg-vk/) (2026, accessed 2026-12-29).
  - **`lsfg-vk.dll` (legacy `Lossless.dll`) is strictly proprietary** and is **NOT bundled** with `lsfg-vk`. Direct source inspection of `lsfg-vk` v2.1.0 (`study-notes/lsfg-vk.md`: `lsfg-vk-pipeline/src/library.cpp` and `lsfg-vk-config/src/config.cpp`) shows v2.1.0 parses **`lsfg-vk.dll`** (from Lossless Scaling's `lsfg-vk` Steam branch), while `fixDllPath()` maps legacy `Lossless.dll` / `LosslessScaling.dll` / folder inputs to `lsfg-vk.dll`. End users must legally own Lossless Scaling on Steam and supply their own copy.
- **Anti-cheat limits:** Vulkan layer injection (`VK_INSTANCE_LAYERS` / environment variables) frequently causes **anti-cheat launch blocks** on Linux-compatible strict anti-cheat games.

### 8.3 Driver-Level Frame Generation: AMD AFMF & NVIDIA Smooth Motion

#### Facts
- **AMD Fluid Motion Frames (AFMF 2 / 2.1; AFMF 3 status):**
  - **AFMF 2 / 2.1 (2024–early 2025):** Integrated in AMD Adrenalin for Radeon RX 6000/7000/9000 and select Ryzen iGPUs; supports **DX11, DX12, Vulkan, and OpenGL**, plus borderless fullscreen. AFMF 2 cut latency **~28%** vs AFMF 1 in AMD's *Cyberpunk 2077* RX 7900 XTX test (paired with Anti-Lag). **Fast Motion Response** automatically pauses FG (repeat/blended frame fallback) during rapid camera pans to prevent severe artifacts.
  - **AFMF 3:** Internal strings (`FrameGenV3` / "Enhanced Mode" referencing native FG pipeline interaction) were discovered in late-2025 AMD driver branches; *could not verify official public stable release as of December 29, 2026*.
  - *Source limit:* Direct canonical URL for AMD's AFMF 2.1 product sheet and Tom's Hardware AFMF 2 latency test did not resolve via automated HEAD/GET check; figures corroborated via search snippets.
- **NVIDIA Smooth Motion:**
  - Launched with **RTX 50 Series** (Jan 2025) and expanded to **RTX 40 Series** via **GeForce Game Ready Driver 581.08 WHQL on August 19, 2025**. Operates at the driver level for 64-bit **DX11, DX12, and Vulkan** games lacking native DLSS FG. Automatically forces **Low Latency Mode** on when enabled via NVIDIA App.
  - Source: [NVIDIA App Global DLSS Overrides & RTX 40 Smooth Motion](https://www.nvidia.com/en-us/geforce/news/nvidia-app-global-dlss-overrides-rtx-40-series-smooth-motion/) (Aug 19, 2025, accessed 2026-12-29).
- **Latency & Overhead (Both Vendors):**
  - Typical added input latency reported across testing: **~10–15 ms** above the native base floor (assuming ≥60–80 FPS base). Sub-45 FPS bases feel noticeably sluggish. GPU overhead reduces native headroom slightly on constrained GPUs/laptops (no engine HUDless mask, so crosshairs/HUD can ghost on fast pans).
- **Anti-cheat limits:** **Very low / negligible** risk — executed inside signed vendor graphics drivers rather than third-party window hooks or modified game DLLs.

### Opinions
- **GPB Legal Rule:** GPB **must never** bundle, redistribute, wrap commercially, or fork `lsfg-vk` (CC BY-NC-ND 4.0) or proprietary Lossless Scaling binaries (`lsfg-vk.dll` / legacy `Lossless.dll`). If GPB supports them on Linux/Windows at all, it may only *detect* a user-installed copy and offer optional launch instructions with clear anti-cheat warnings.
- Driver-level **AFMF 2.1 / Smooth Motion** is strictly safer than Lossless Scaling for online games, and **in-engine DLSS/FSR/XeSS FG** always beats both in HUD clarity and disocclusion stability.

---

## 9. Dual-GPU Offload for Frame Generation (LSFG / Secondary GPU)

### Facts
In a dual-GPU LSFG setup (Windows), **GPU 1** renders the game while **GPU 2** (with the monitor plugged into GPU 2) runs LSFG and scans out to the display. Every single base frame must be copied across the motherboard **PCIe bus** from GPU 1 VRAM → (typically host RAM bounce via Windows DXGI/WGC desktop compositor) → GPU 2 VRAM.

#### Exact Raw Uncompressed Framebuffer Bandwidth (Decimal GB/s = $10^9$ B/s)
*Calculated directly from pixel dimensions × bytes/pixel (4 B/px for 8-bit SDR or `R10G10B10A2`; 8 B/px for 16-bit FP16 scRGB HDR):*

| Resolution & Format | Size / Frame | @ 60 Base FPS | @ 120 Base FPS | @ 240 Base FPS |
| :--- | :--- | :--- | :--- | :--- |
| **1080p** (4 B/px) | 8.29 MB | 0.50 GB/s | 1.00 GB/s | 1.99 GB/s |
| **1080p** (8 B/px HDR) | 16.59 MB | 1.00 GB/s | 1.99 GB/s | 3.98 GB/s |
| **1440p** (4 B/px) | 14.75 MB | 0.88 GB/s | 1.77 GB/s | 3.54 GB/s |
| **1440p** (8 B/px HDR) | 29.49 MB | 1.77 GB/s | 3.54 GB/s | 7.08 GB/s |
| **4K** (4 B/px) | 33.18 MB | 1.99 GB/s | 3.98 GB/s | 7.96 GB/s |
| **4K** (8 B/px HDR) | 66.36 MB | 3.98 GB/s | 7.96 GB/s | 15.93 GB/s |

#### Unidirectional PCIe Effective Payload & Minimum 1-Frame Serialization Time
*Assuming ~88% effective DMA payload after 128b/130b encoding + TLP/protocol overhead (theoretical raw: 3.0 x4 = 3.94 GB/s, 4.0 x4 = 7.88 GB/s, 4.0 x8 / 5.0 x4 = 15.75 GB/s):*

| Secondary Slot Link | ~Effective Bandwidth | 1440p 4B/px | 1440p 8B/px HDR | 4K 4B/px | 4K 8B/px HDR |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **PCIe 3.0 x4** | ~3.47 GB/s | **4.26 ms** | **8.51 ms** | **9.57 ms** | **19.15 ms** |
| **PCIe 4.0 x4** | ~6.93 GB/s | **2.13 ms** | **4.25 ms** | **4.79 ms** | **9.57 ms** |
| **PCIe 4.0 x8 / 5.0 x4** | ~13.86 GB/s | **1.06 ms** | **2.13 ms** | **2.39 ms** | **4.79 ms** |

> **Key Physical Constraint:** A single **4K FP16 HDR frame (66.36 MB)** over **PCIe 3.0 x4** takes **19.15 ms** minimum just to serialize once across the bus — *longer than an entire 60 Hz frame budget (16.67 ms)*, guaranteeing queuing stalls, frame pacing breakdown, and massive latency spikes even before optical flow executes! (And without direct P2P DMA, the copy traverses GPU 1 → system RAM → GPU 2, sharing PCIe/DMI and memory controller contention.)

#### Real-World Benchmarks & Findings
- **Gamers Nexus — "Dual-GPU Fake Frame Latency Benchmarks: $7 Lossless Scaling Frame Generation Test" (published December 7, 2025):** Measured click-to-photon end-to-end latency using hardware latency testers across single-GPU vs dual-GPU LSFG setups. Findings confirmed:
  1. Offloading LSFG to a secondary GPU prevents LSFG from stealing render time from a 99–100%-loaded primary GPU, recovering real base FPS and lowering latency vs heavily contended single-GPU LSFG.
  2. Frame transfer across PCIe still adds baseline transport overhead (several ms) and **cannot** remove the fundamental interpolation latency floor; weaker secondary GPUs further increase latency.
  3. Native rendering with Reflex/Anti-Lag **always** achieves the lowest end-to-end latency; in-engine FG sits in the middle; external LSFG (even dual-GPU) sits higher.
  - Source: [Gamers Nexus YouTube — Dual-GPU Fake Frame Latency Benchmarks](https://www.youtube.com/watch?v=GDvfIbRIb3U) (Dec 7, 2025, accessed 2026-12-29). *(Source limit: exact per-bar ms chart readings from the video are not reproduced here because no official written article table with verbatim ms numbers was found.)*

### Estimates
- **Practical Slot Rule of Thumb:** Community benchmarks converge around avoiding sustained >~40% link saturation (especially over chipset-attached DMI lanes shared with NVMe SSDs/USB) to prevent micro-stutter bursts during asset streaming. Minimum practical secondary links: **PCIe 3.0 x4** for 1080p/moderate 1440p SDR; **PCIe 4.0 x4** (ideally CPU-attached) or **3.0 x8 / 4.0 x8** for high-refresh 1440p HDR or 4K.

### Opinions
- Dual-GPU LSFG is a legitimate **enthusiast tinkerer** optimization (reusing an existing secondary card/iGPU with proper slot bandwidth), **not** a general GPB feature: it increases system power draw, PSU requirements, chassis thermals, driver complexity, and display-routing failure modes, and fails catastrophically on bandwidth-starved slots.

---

## 10. Technical Proof: Why "Lossless Quality + Zero Latency + Big FPS Gain" Is Impossible

This claim violates **information theory, real-time causality, and hardware resource bounds** simultaneously.

### Proof by Contradiction Across the Three Axes

#### 1. Spatial/Temporal Upscaling Cannot Be Simultaneously "Lossless" and Yield "Big FPS Gain"
- **Fact (Nyquist-Shannon Sampling Theorem):** Rendering at Performance mode ($s = 2.0\times$, 25% of pixels) discards **75% of raw spatial samples** per frame. Any signal containing spatial frequency components above half the *reduced* sampling rate ($f_s / 2$) aliases irreparably.
- Temporal accumulation and neural priors (DLSS 4.5, FSR 4.1, XeSS) **statistically infer** missing high-frequency detail rather than recovering ground-truth information. When a surface is **newly disoccluded**, changes lighting discontinuously, or moves non-rigidly (particles, water, hair, UI), no prior history exists — the network *must* hallucinate or fall back to blurry/aliased spatial reconstruction.
- *Therefore:* Big FPS gain via lower render resolution **always** sacrifices deterministic ground-truth fidelity (even when perceptually preferable to poor native TAA).

#### 2. Frame Generation Cannot Have "Zero Added Latency"
- **Fact (Causal Interpolation Floor):** True **interpolation** of a synthetic frame $F_{t + 0.5}$ between two real frames $F_t$ and $F_{t+1}$ is strictly **non-causal** — you cannot compute $F_{t+0.5}$ until **$F_{t+1}$ has finished rendering** (or at least until late shading/motion buffers complete).
  - Wait time floor for 2× interpolation at base frame time $T_{\text{base}}$:
    $$\Delta L_{\text{wait}} \ge T_{\text{base}}$$
    At 30 real FPS ($T_{\text{base}} = 33.3\text{ ms}$), holding $F_t$ adds **33.3 ms minimum** before optical flow, display flip metering, or scanout even run. At 60 real FPS, $\Delta L_{\text{wait}} \ge 16.7\text{ ms}$.
  - On top of waiting, running the FG pass consumes finite GPU execution time ($\Delta L_{\text{fg}} > 0$), and even **extrapolation** (predicting $F_{t+0.5}$ from $F_{t-1}, F_t$ without waiting for $F_{t+1}$) still incurs finite inference time *plus* severe disocclusion/unseen-event error (a muzzle flash or enemy appearing at $t+0.5$ cannot exist in past frames).
  - Even **NVIDIA Reflex 2 Frame Warp** only corrects **camera-rotation** perspective using latest mouse orientation — it **cannot** advance game physics, hit registration, enemy positions, animations, or click-to-fire events.
- *Therefore:* Zero added latency + big FPS gain from synthetic frames is physically impossible. Even paired with Reflex/Anti-Lag 2/XeLL, FG latency is measured *against* native **with** low-latency ON, where FG **always** measures slower in click-to-photon ms at the same base FPS.

#### 3. Big FPS Gain Cannot Have "Zero GPU/VRAM/Bandwidth Overhead"
- Every ML upscaler, denoiser, optical-flow pass, and FG swapchain buffer consumes finite **Tensor/ALU cycles, memory bandwidth, and VRAM** (e.g., ~12% FPS non-FP8 cost on RTX 20/30 for DLSS 4.5 SR; +60% first-frame GPU cost on LSFG 4.0 vs 3.1; 66.36 MB/frame at 4K FP16 HDR over PCIe).
- On VRAM-constrained GPUs (e.g., 8 GB at 1440p/4K), buffer overhead can cause **net negative 1% lows** due to PCIe paging to system RAM.

### Summary Trade-Off Triangle
- Pick **low latency + lossless native frames** → accepts lower FPS (or lower resolution/settings).
- Pick **high FPS + near-native perceptual quality** → requires **in-engine ML upscaling** (accepts non-lossless hallucination/disocclusion edge cases + GPU model cost).
- Pick **huge visual smoothness (2×–6×)** → requires **in-engine FG/MFG** on a healthy ≥60 real FPS floor + Reflex/Anti-Lag 2/XeLL (accepts ≥1-frame latency penalty, VRAM cost, and minor warping).

---

## 11. GPB Design Recommendations (Opinions, Grounded in Above Facts)

1. **Honest Framing Only:** GPB must present upscaling and FG as **explicit user-controlled trade-offs** ("Lower render load for FPS", "Smoothness vs Input Lag"), never as "free FPS" or "lossless boost."
2. **Safe Detection & Preset Guidance (Zero Tampering):**
   - Detect hardware capabilities cleanly (GPU vendor/generation → FP8 support for DLSS 4.5 / FSR 4, XMX vs DP4a, Apple Silicon / macOS 26+ Metal 4, PCIe link speed/width if dual-GPU detected).
   - Recommend **in-engine** upscaling/FG first (with vendor-appropriate model guidance, e.g., DLSS Model K on RTX 20/30 to avoid non-FP8 penalty; FSR 3.1 vs 4.1 trade-off note on RDNA 2/3).
   - Recommend **Reflex / Anti-Lag 2 / XeLL** alongside any FG toggle, and warn clearly if base FPS drops below ~60 FPS (or ~70–80 for driver/external FG).
3. **Strict Anti-Cheat & Legal Boundaries:**
   - **Never** perform automated DLL swapping (`nvngx_dlss.dll`, OptiScaler injection) inside game directories.
   - **Never** bundle or redistribute proprietary Lossless Scaling binaries (`lsfg-vk.dll` / legacy `Lossless.dll`) or `lsfg-vk` (CC BY-NC-ND 4.0 — prohibits commercial/derivative bundling).
   - **Never** suggest disabling macOS SIP or bypassing Vanguard/EAC/BattlEye checks.
4. **Cross-Platform Reality Check:**
   - **Windows:** Full visibility into vendor driver toggles (Smooth Motion, AFMF 2.1, RSR, NIS) + optional user-owned Lossless Scaling launcher guidance (with dual-GPU PCIe bandwidth check calculator built in!).
   - **Linux / SteamOS:** Safe built-in `gamescope` scaling (FSR 1.0 / NIS / Integer Scaling) + optional detection/docs for user-installed `lsfg-vk` (respecting CC BY-NC-ND 4.0 and anti-cheat warnings).
   - **macOS:** Advisory-only for native MetalFX / macOS Game Mode / resolution scaling (no injection possible or safe).

---

## 12. Source Index & Verification Status (All Accessed 2026-12-29)

1. NVIDIA — *DLSS 4 Multi Frame Generation & AI Innovations* (Jan 2025): https://www.nvidia.com/en-us/geforce/news/dlss4-multi-frame-generation-ai-innovations/
2. NVIDIA — *CES 2026 GeForce RTX Announcements (DLSS 4.5)* (Jan 5, 2026): https://www.nvidia.com/en-us/geforce/news/ces-2026-nvidia-geforce-rtx-announcements/
3. NVIDIA — *NVIDIA App DLSS 4.5 Dynamic Multi Frame Generation Available Now* (Mar 31, 2026): https://www.nvidia.com/en-us/geforce/news/nvidia-app-dlss-4-5-dynamic-multi-frame-generation-available-now/
4. NVIDIA — *NVIDIA App Global DLSS Overrides & RTX 40 Series Smooth Motion* (Aug 19, 2025, Driver 581.08): https://www.nvidia.com/en-us/geforce/news/nvidia-app-global-dlss-overrides-rtx-40-series-smooth-motion/
5. NVIDIA — *Reflex 2 with Frame Warp Available Now in THE FINALS* (Dec 2026): https://www.nvidia.com/en-us/geforce/news/reflex-2-frame-warp-available-now-in-the-finals/
6. igor'sLAB — *NVIDIA Reflex 2 Frame Warp Analysis* (Dec 2026): https://www.igorslab.de/en/nvidia-reflex-2-frame-warp-74-percent-lower-pc-latency/
7. TechPowerUp — *NVIDIA GeForce RTX 50 Technical Deep Dive (p. 4: DLSS 4 VRAM/Flip Metering)* (Jan 2025): https://www.techpowerup.com/review/nvidia-geforce-rtx-50-technical-deep-dive/4.html
8. TechPowerUp — *NVIDIA DLSS 4.5 Dynamic MFG and 6X Mode Officially Arrive* (Mar 31, 2026): https://www.techpowerup.com/347894/nvidia-dlss-4-5-dynamic-multi-frame-generation-and-6x-mode-officially-arrive
9. Digital Foundry — *NVIDIA Announces DLSS 4.5 New Transformer Model* (Jan 2026): https://www.digitalfoundry.net/news/2026/01/nvidia-announces-dlss-4-5-new-transformer-model-already-live
10. ComputerBase — *NVIDIA DLSS 4.5 Super Resolution Test (RTX 20/30/40/50 FP8 overhead)* (Jan 2026): https://www.computerbase.de/artikel/grafikkarten/nvidia-dlss-4-5-super-resolution-test.95687/seite-3
11. AMD GPUOpen — *AMD FSR 3 / UE 5.6 / Redstone*: https://gpuopen.com/learn/amd-fsr3-ue5-6-redstone/
12. AMD GPUOpen — *AMD FSR SDK 2.3 Blog*: https://gpuopen.com/learn/amd-fsr-sdk-2-3-blog/
13. AMD GPUOpen — *AMD Radeon Anti-Lag 2 SDK*: https://gpuopen.com/anti-lag-2/
14. AMD Newsroom — *AMD FSR Upscaling 4.1 Boosts Frames & Image Quality* (2026): https://newsroom.amd.com/news/amd-fsr-upscaling-4-1-boosts-frames-image-quality/
15. Digital Foundry — *AMD FSR 3.1 Tested in Ratchet & Clank, Spider-Man and More* (2024): https://www.digitalfoundry.net/articles/digitalfoundry-2024-amd-fsr-31-tested-in-ratchet-and-clank-spider-man-and-more
16. AMD — *Radeon Super Resolution (RSR)*: https://www.amd.com/en/products/software/adrenalin/radeon-super-resolution.html
17. AMD GPUOpen — *FidelityFX-FSR GitHub*: https://github.com/GPUOpen-Effects/FidelityFX-FSR
18. Intel — *XeSS SR Developer Guide (1.3+ scaling ratios)*: https://www.intel.com/content/www/us/en/developer/articles/technical/xess-sr-developer-guide.html
19. Intel — *XeSS GitHub Repository*: https://github.com/intel/xess
20. Phoronix — *Intel XeSS 2.1 Released (DP4a cross-vendor FG & XeLL)* (Jul 31, 2025): https://www.phoronix.com/news/Intel-XeSS-2.1-Released
21. TechPowerUp — *Intel XeSS 3 Expands Multi-Frame Generation Support*: https://www.techpowerup.com/341767/intel-xess-3-expands-multi-frame-generation-support-to-all-xess-2-titles
22. Apple Developer — *`MTLFXFrameInterpolator`*: https://developer.apple.com/documentation/metalfx/mtlfxframeinterpolator
23. Apple Developer — *`MTLFXTemporalDenoisedScalerDescriptor`*: https://developer.apple.com/documentation/metalfx/mtlfxtemporaldenoisedscalerdescriptor
24. Apple Developer — *Interpolating Frames with MetalFX*: https://developer.apple.com/documentation/metalfx/interpolating-frames-with-metalfx
25. NVIDIA GameWorks — *NVIDIA Image Scaling (NIS) GitHub (MIT)*: https://github.com/NVIDIAGameWorks/NVIDIAImageScaling
26. Qualcomm — *Introducing Snapdragon Game Super Resolution 2 (SGSR 2)* (Oct 2024): https://www.qualcomm.com/developer/blog/2024/10/introducing-snapdragon-game-super-resolution-2
27. Snapdragon Game Studios — *`snapdragon-gsr` GitHub (BSD-3-Clause)*: https://github.com/SnapdragonGameStudios/snapdragon-gsr
28. SteamDB — *Lossless Scaling 3.3 / LSFG 4.0 Patch Notes* (Dec 18, 2026): https://steamdb.info/patchnotes/19655272/
29. Lossless Scaling — *Adaptive Frame Generation*: https://losslessscaling.com/adaptive-frame-generation/
30. `lsfg-vk` — *Release v2.0.0* (Sep 5, 2026): https://lsfg-vk.dev/blog/release-v2.0.0/
31. `lsfg-vk` — *Important Changes to `lsfg-vk` (GitHub exit & CC BY-NC-ND 4.0)* (2026): https://lsfg-vk.dev/blog/important-changes-to-lsfg-vk/
32. Gamers Nexus — *Dual-GPU Fake Frame Latency Benchmarks: $7 Lossless Scaling Frame Generation Test* (Dec 7, 2025): https://www.youtube.com/watch?v=GDvfIbRIb3U

### Explicit Source Gaps ("Could Not Find Verified Source")
- Standardized cross-game LDAT/OSRTT ms latency table covering **DLSS 4.5 6X Dynamic MFG**, **FSR Redstone ML FG + Anti-Lag 2**, **XeSS 3 4× MFG**, and **Apple `MTLFXFrameInterpolator`** on identical hardware.
- Official per-resolution isolated **VRAM MB tables** for DLSS 4.5 6X MFG, FSR 4/4.1 ML FG, XeSS 3 MFG, and MetalFX Frame Interpolation (only vendor-cited deltas like DLSS 4's −400 MB / −30% in *Darktide* are verified).
- Direct canonical resolved URLs for **AMD AFMF 2.1 release sheet**, **AFMF 3** public stable release (unreleased as of Dec 29, 2026), **TechPowerUp FSR 4.1 RDNA 3 INT8** article, and **`lsfg-vk` v2.1.0** release blog (corroborated via search snippets; omitted as raw links rather than guessed).
- Written verbatim ms latency table from Gamers Nexus' December 7, 2025 dual-GPU LSFG video.
