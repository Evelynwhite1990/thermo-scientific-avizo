<h1 align="center">Thermo Scientific Avizo - 3D Imaging and Analysis Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0a7ea4?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Thermo Scientific Avizo - 3D visualization, micro-CT analysis, image segmentation, quantitative morphology</i></p>

<p align="center"><img src="./assets/cover.png" alt="Thermo Scientific Avizo on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://evelynwhite1990.github.io/thermo-scientific-avizo/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Thermo Scientific Avizo

Thermo Scientific Avizo is a desktop application from Thermo Fisher Scientific for visualizing, processing, and quantifying 3D image data from micro-CT, MRI, and microscopy sources. It combines segmentation, surface generation, and measurement tools in a single Windows workspace.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (1909 or later) | Windows 11 64-bit |
| CPU | Quad-core x64, 2.5 GHz | 8-core x64, 3.0 GHz or higher |
| RAM | 16 GB | 64 GB or more |
| GPU | OpenGL 3.3 capable, 2 GB VRAM | Discrete GPU, 8 GB VRAM, current drivers |
| Storage | 20 GB free for installation and cache | NVMe SSD with 100 GB free for datasets |
| Dataset size | Volumes up to 2 GB in memory | 64-bit build with out-of-core loading for larger volumes |

## Recipes

### Recipe 1: Import a micro-CT stack and correct beam hardening

Load a reconstructed CT volume and reduce cupping artifacts before analysis.

1. Choose File > Open and select the folder of TIFF or DICOM slices, then confirm the voxel size in the import dialog.
2. Open the Data module and verify the histogram range covers the full gray scale.
3. Apply Image Processing > Filters > Beam Hardening Correction and set the correction order to match the scanned material.
4. Compare the corrected volume against the original in a linked Ortho slice view.

**Gotcha:** Beam hardening correction needs a roughly cylindrical or uniform sample region, so cropping out mounting hardware first gives a cleaner fit.

### Recipe 2: Segment pores with interactive thresholding

Separate pore space from solid material in a foam or rock sample.

1. Load the volume and open Segmentation > Threshold to view the histogram.
2. Drag the lower bound until the pore phase is highlighted in the preview, then click Apply.
3. Run Segmentation > Remove Small Spots with a size filter tuned to your voxel resolution.
4. Save the label field as an .am label file so it can be reused in later sessions.

**Gotcha:** Threshold values are intensity based, so recalibrate them whenever the scanner settings or reconstruction kernel change.

### Recipe 3: Generate a surface mesh from a label field

Turn a segmented phase into an STL or OBJ mesh for measurement or 3D printing.

1. Right-click the label field in the Project view and choose Generate Surface.
2. Set the smoothing iterations and target triangle count in the Surface Generation dialog.
3. Inspect the result in the 3D viewer and check for holes or inverted normals.
4. Export with File > Export > Surface and pick STL or OBJ.
​
**Gotcha:** Heavy smoothing shrinks thin features, so keep iterations low when measuring struts or trabeculae.

### Recipe 4: Measure porosity and pore size distribution

Quantify void fraction and pore diameters across a full scan.

1. Open Analysis > Material Statistics on the segmented pore label field.
2. Select volume fraction and connected component measurements, then run the analysis.
3. Open Analysis > Label Analysis to compute individual pore volumes and equivalent diameters.
4. Export the results table to CSV for plotting.
​
**Gotcha:** Pores touching the volume boundary are counted as open, so exclude border-labeled components before reporting the distribution.
​
### Recipe 5: Register a follow-up scan to a baseline

Align two scans of the same sample taken at different times.

1. Load both volumes and confirm they share the same voxel dimensions in the Data module.
2. Open Registration > Rigid Registration and set the baseline as reference, the follow-up as moving.
3. Choose a similarity metric such as normalized mutual information and run a coarse-to-fine schedule.
4. Inspect the fused overlay in Ortho view, then apply the transform to the moving volume.

**Gotcha:** Large repositioning between scans needs a manual pre-alignment, otherwise the optimizer can settle in a local minimum.
​
### Recipe 6: Build an animation for a report or presentation

Produce a rotating or clipping-plane movie of a rendered model.

1. Set up the camera and materials in the 3D viewer, then open the Animation editor.
2. Add keyframes for camera rotation or a moving clipping plane at chosen time points.
3. Set the frame rate and duration in the animation properties.
4. Choose Export > Movie and select MP4 or a frame sequence.

**Gotcha:** Animation renders use the viewer's current display settings, so switch to the final quality mode before exporting.

## FAQ

### Can Avizo open DICOM series directly from a scanner export?

Yes. Use File > Open on the folder and confirm slice spacing in the import dialog, since the DICOM header sometimes disagrees with the reconstruction log.

### Does Avizo support scripting for repeated analyses?

Yes. Avizo includes a Tcl-based console and Python integration, so threshold values, measurement pipelines, and exports can be scripted and replayed on new datasets.

### How large a volume can Avizo handle on a standard workstation?

With the 64-bit build and enough RAM, volumes in the tens of gigabytes load with out-of-core access, but interactive segmentation speed depends mainly on available memory and GPU.

### Can I import CAD or mesh files alongside voxel data?

Yes. STL, OBJ, and PLY surfaces can be loaded into the same project as image volumes and used as references, clipping geometry, or registration targets.

## Notes

Thermo Scientific Avizo is a trademark of Thermo Fisher Scientific. Windows is a trademark of Microsoft Corporation. Feature names, file formats, and menu paths referenced here follow the vendor's desktop documentation and may change between releases.

<!-- m:e2ced416b3 -->

