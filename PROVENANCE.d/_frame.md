# Provenance

Every citation needs a source, locator and read value (`direct`, `via` or `none`).
Write `missing` for a locator that was not read. Before a task uses a source, it adds a row here
(title, address, date, sha256 of the fetched file, terms, what is used).

## Constants of the first version (`spec/constants.tsv`)

Used from each source: numbers and the names of quantities, with a citation. No text is copied.
The planner of the ricemath libraries read these documents on 2026-12-24. The first task reads them again and adds the sha256 values.

| Source | Address | What is used |
|---|---|---|
| CODATA 2022 adjustment (Mohr, Newell, Taylor, Tiesinga 2024) | https://arxiv.org/abs/2409.03787 | G, c, h, k, e, Stefan-Boltzmann constant (Table XXXII) |
<!-- parts -->

### Fetched documents

| Title | Address | Date | sha256 | Terms | What is used |
|---|---|---|---|---|---|
| CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Mohr, Newell, Taylor, Tiesinga) | https://arxiv.org/pdf/2409.03787 | 2026-12-25 | e28b75e78eb78978772f8bd7fb61735e62c9f7532e25d77afaf8183321c8d1a5 | arXiv e-print (the arXiv non-exclusive licence or a more open one, as the task states; the document text names no other licence). Read and cited only; its text is not republished. File: `docs/sources/arxiv-2409.03787.pdf` (not in the package). | Numbers of G, c, h, k, e and the Stefan-Boltzmann constant, read directly in Table XXXII (read: direct). |
| NASA Reference Publication 1123, Design of Power-Transmitting Shafts (1984) | https://ntrs.nasa.gov/api/citations/19840018973/downloads/19840018973.pdf | 2026-12-25 | b8c0a76b1525b1d0b4c9206a8ec77eb42c8bcfa224c0266623804d728cdf13ef | Publication of the United States government (NASA); the document text prints no copyright notice and the task states it is public. Read and cited only; its text, tables and figures are not republished. File: `docs/sources/ntrs-19840018973.pdf` (not in the package). | Equation 20 (rule of thumb for the endurance limit), equation 21 (size factor, read on the page image) and equation 22 (size factor above 50 mm), each number read on the page image. Equations 16 and 17 (p. 8-9: elliptic relation and the diameter of a shaft under reversed bending with steady torsion) and equation 18 (distortion-energy diameter under fluctuating bending and torsion), each read on the page image. Equation 24 (fatigue notch factor `Ke = 1 + q (Kt - 1)`, with the definition of the notch sensitivity `q` of figure 5; the figure curves are not used). |
| NASA Technical Paper 2013-215305 REV1, Rolling Bearing Life Prediction, Theory, and Application (Zaretsky, 2016) | https://ntrs.nasa.gov/api/citations/20160013905/downloads/20160013905.pdf | 2026-12-25 | 41a801ac89554e2fe675f85574dcda360297eda1207ad70b57d0bf15fa02f860 | Publication of the United States government (NASA); the task states it is public and the text prints no copyright notice. Read and cited only; its text, tables and figures are not republished. File: `docs/sources/ntrs-20160013905.pdf` (not in the package). | The equivalent load relation `P = X Fr + Y Fa` (eq. 3, p. 3, read on the page image), the load-life relation `L10 = (C/P)^3` for a ball bearing (eq. 8, p. 4) and the roller exponent 10/3 of Lundberg and Palmgren (p. 10). |
| NASA Reference Publication 1152, Gearing (1986) | https://ntrs.nasa.gov/api/citations/19860005142/downloads/19860005142.pdf | 2026-12-25 | 4d3fceca1e76ca11d2732c052e3a82ba84edef8a52c58a0f7f41c541104c9a7b | Publication of the United States government (NASA); the task states it is public and the text prints no copyright notice. Read and cited only; its text, tables and figures are not republished. The paid gear standard that the text mentions is not used. File: `docs/sources/ntrs-19860005142.pdf` (not in the package). | The strength-of-materials form of the Lewis bending stress (section 4.1, equations 50 to 52, p. 26-27, read on the page image). |

## Planner records (`spec/calibrations/*.md`)

The records name their sources. A record is not a value of the library until a task reads its source again,
see `spec/calibrations/README.md`.
| NASA Reference Publication 1228, Fastener Design Manual (1990) | https://ntrs.nasa.gov/api/citations/19900009424/downloads/19900009424.pdf | 2026-12-25 | 7942e1937732b71a8a86b10b9c9454ea434220ffef7214cdb22696a5cc494602 | Publication of the United States government (NASA); the task states it is public. The text reprints one magazine figure with a copyright line of its publisher; nothing of that reprint is used. Read and cited only; its text, tables and figures are not republished. File: `docs/sources/ntrs-19900009424.pdf` (not in the package). | The definitions of the bolted joint (stiffness, joint constant, preload, proof load) and the torque relation `T = K F d` (section on the alternative torque formula). The K formula of that section is not used: K is an argument. |
| https://raw.githubusercontent.com/ricemath/ricemath-beams/cf8d8115f098bbce09c3b430c688cb653932723a/.github/workflows/platform-tests.yml | 2026-12-26 | f6a55ae15cc8844604efa877e311a43e4262b05db07b0605e61539aadd92392e | docs/sources/ci/platform-tests.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-beams/cf8d8115f098bbce09c3b430c688cb653932723a/.github/workflows/platform-wheels.yml | 2026-12-26 | a8cab259fa593e00411ca7688a80570fa9e6cfac9c1997404c354fb8503d4616 | docs/sources/ci/platform-wheels.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/c-release.yml | 2026-12-26 | f35b66fda1878580f64a2296230483306b46e8f23689a9b72e1a2ab8f22b9a9d | docs/sources/ci/c-release.yml |
