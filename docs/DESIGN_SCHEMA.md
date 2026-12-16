# Design schema 2.0

Analysis records a design type and a set of fields. Each field carries a source:

- `OBSERVED` comes from pixels, computed CSS, or layout measurement.
- `INFERRED` is a visual interpretation and is not treated as a measurement.
- `USER_DEFINED` is text the user saved.
- `UNKNOWN` is left unspecified. The prompt tells the next tool not to invent it.

Design types are `website`, `photography`, `illustration`, `branding`, `editorial`, `presentation`, and `unknown`. Detection uses the title and tags. The user can change the type.

A model result cannot replace an `OBSERVED` or `USER_DEFINED` value. A color that is not in the measured palette is kept as a conflict and is not merged into the palette. Motion timing inferred from a still image is discarded. A font name that disagrees with measured CSS stays with the measured name.

Measured colors and recommended tokens are separate. Token export remains schema 1.0 and marks pixel colors as observed.

Prompt version `2.0.0` writes six texts from those fields: `universal`, `web`, `image`, `ui`, `presentation`, and `branding`. Each one is generated locally from the stored fields. None of them is a live model response unless a later approved analysis says so in the revision record.

A revision stores the provider, model, time, prompt version, input hash, and schema version when that information exists. Restoring a revision does not delete the others.
