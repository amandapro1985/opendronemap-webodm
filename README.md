<h1 align="center">Opendronemap Webodm - Open-Source Photogrammetry Processing for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-166534?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><i>Opendronemap Webodm - drone mapping, 3D reconstruction, orthomosaic, point cloud, local photogrammetry</i></p>

<p align="center"><img src="./assets/cover.png" alt="Opendronemap Webodm on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://amandapro1985.github.io/opendronemap-webodm/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Opendronemap Webodm

WebODM is the browser-based interface for OpenDroneMap, an open-source photogrammetry project that turns drone photos into orthomosaics, point clouds, digital elevation models, and textured 3D models. It runs on a local machine through Docker or connects to a remote processing node.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | 4 cores | 8 cores or more |
| RAM | 8 GB | 32 GB |
| GPU or network | Integrated graphics | Dedicated GPU with 4 GB VRAM |
| Storage | 20 GB free | 100 GB SSD |
| Product-specific | Docker Desktop installed | WSL 2 backend with 8 GB allocated |

## Recipes

### Recipe 1: Create your first project from drone images

Load a folder of aerial photos and start the default reconstruction pipeline.

1. Open WebODM in your browser and click **Add Project**.
2. Give the project a name and confirm with **Save**.
3. Inside the project, click **Select Images and GCP** and choose your JPEG or TIFF folder.
4. Click **Review** then **Start Processing** and accept the default options.

**Gotcha:** Images without GPS EXIF tags will fail at the reconstruction stage unless you supply a GCP file.

### Recipe 2: Switch processing options to use a GPU node

Send heavy tasks to a GPU-enabled node to cut reconstruction time.

1. Open **Administration** then **Processing Nodes**.
2. Select your node and click **Edit**.
3. Set **Max Images** and **Max Parallel Images** to values your GPU memory can hold.
4. Save, then pick that node from the **Processing Node** dropdown when starting a task.

**Gotcha:** Lowering Max Images too far stalls large jobs in queue, so tune values against available VRAM.

### Recipe 3: Export an orthophoto as GeoTIFF

Download the finished orthomosaic with georeferencing preserved.

1. Open the completed task and click the **Assets** tab.
2. Locate the orthophoto entry and click **Download**.
3. Choose **GeoTIFF (.tif)** rather than the PNG preview.
4. Open the file in QGIS or your GIS tool to confirm the coordinate system.
​
**Gotcha:** The PNG preview loses georeferencing, so always pick the GeoTIFF for GIS work.

### Recipe 4: Add ground control points before processing

Improve absolute accuracy by importing surveyed GCP coordinates.
​
1. Click **Select Images and GCP** and choose your images.
2. Select **Edit GCP** and click **Import GCP File** to load a `.txt` file in UTM format.
3. Drag each GCP marker onto its matching pixel in at least three images.
4. Save the GCP file and click **Review** then **Start Processing**.

**Gotcha:** GCP coordinates must match the CRS of your images, or the model will be offset.

### Recipe 5: Generate a textured 3D model

Produce an OBJ model with texture from a completed task.

1. Under **Task Options**, enable the **3D Model** option before running.
2. Set **Mesh Octree Depth** to 12 for balanced detail on most datasets.
3. Start processing and wait for the task to complete.
4. On the **Assets** tab, download the `.obj` and accompanying `.mtl` and texture files together.

**Gotcha:** Depth above 13 on large datasets can exhaust RAM, so raise it only with enough memory.

### Recipe 6: Manage disk space across old tasks

Free storage by removing intermediate files from finished tasks.

1. Open **Dashboard** and sort tasks by date.
2. Select stale tasks and click **Delete** to remove them and their assets.
3. For retained tasks, open the task and use **Edit** to clear unused intermediate outputs.
4. Empty Docker images and volumes via **Docker Desktop** then **Clean / Purge data**.
​
**Gotcha:** Deleting a task also removes its downloadable assets, so export orthophotos and models first.

## FAQ

### Can WebODM run without Docker on Windows?
WebODM is distributed through Docker, so Docker Desktop is the supported path on Windows. A native Windows installer variant exists for WebODM but still relies on a containerized OpenDroneMap backend.
​
### How many images can one task handle?
The practical limit depends on RAM and the processing node. Most Windows setups handle 300 to 800 images per task comfortably, while very large datasets benefit from a GPU node or a split into sub-models.

### Where are WebODM project files stored on disk?
Projects live inside the Docker volume mapped to the `webodm_appmedia` folder. You can locate it through Docker Desktop under **Volumes** and back it up by copying that folder.

### Can I process images offline?
Yes. WebODM and OpenDroneMap run fully offline once the Docker images are pulled, and no images are uploaded to a third party when you use a local processing node.

## Notes

WebODM and OpenDroneMap are open-source projects maintained by their respective contributors. Windows, Docker Desktop, and any GIS tools referenced are trademarks of their owners. Feature availability and processing behavior can change between WebODM releases, so check the project documentation for the version you run.

<!-- m:7980723096 -->
