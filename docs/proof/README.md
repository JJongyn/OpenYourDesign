# One comparison

On 17 December 2026, one coding agent built the same new page three times. The HTML files were not edited afterward.

The subject was North Glass, a fictional harbor workshop:

- Name: North Glass
- Line: Glass cut, leaded, and set for harbor houses.
- A repaired sash, ready Thursday
- Leaded pane, six weeks
- One short paragraph written by the agent
- Footer: North Glass · Harbor road · By appointment

The reference was the captured page in [demo/official-sites/apple](../../demo/official-sites/apple). It is someone else's storefront. The new page is not that company.

| Run | Input | Output |
| --- | --- | --- |
| Text | The brief above, and a request for a finished page. No reference. | [text/index.html](text/index.html) |
| Screenshot | The brief, plus `original.png` from the capture. | [screenshot/index.html](screenshot/index.html) |
| DESIGN.md | The brief, plus `DESIGN.md` from the capture. No image. | [design-md/index.html](design-md/index.html) |

Each run was isolated. The text run and the screenshot run were told not to read the repository. The DESIGN.md run was allowed to read that one file.
