# BD-007 fixtures

These are shaped like the 2023 NEI supporting-data page, its gaftp files and the TSD book on gaftp.
`scripts/archive/test_bd_007.py` serves them over HTTP on 127.0.0.1. In each page, `{gaftp}` is replaced with the
fixture server's address. The zips are small and opaque: their member bytes stand in for the real files and nothing
parses them, but their central directories and CRCs are real.

| Set | Files | Expected |
|---|---|---|
| honest | `supporting.html` links the facility-process zip and the SMOKE point flat file (plus an onroad flat file, out of scope) and a documentation page that does not resolve; the two zips; `tsd/`, a TSD book with a page, a stylesheet that refers to a figure, a script, figures and links to a CDN and GitHub | `Captured`; the TSD is captured whole within its directory; the external references and the dead documentation link are logged, not counted |
| honest | `supporting_tsd_documented_missing.html` says the TSD is "coming soon" | with no TSD on gaftp: a documented-missing receipt, still `Captured` |
| planted | `supporting_flatfile_unavailable.html` says the SMOKE point flat file is "temporarily unavailable" and does not link it | a documented-missing receipt, and the row is `Partial` naming `required:smoke_point_flat_file` |
| planted | `supporting_undocumented_gap.html` omits the flat file without a word | `Partial`, undocumented |
| planted | `supporting_withdrawn.html` says both point files are withdrawn and links neither | `Partial`, never `Captured` |
| planted | `SmokeFlatFile_POINT_20260720_truncated.zip`, the honest flat file with its last 40 bytes cut | fails the zip integrity check; never recorded as captured |
