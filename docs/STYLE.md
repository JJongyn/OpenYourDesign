# Personal style

OpenYourDesign 0.6.0 does not show a My Style screen. Stored preference rows are left in the library and are not a product feature. Reuse a reference through its Design Prompt or DESIGN.md.

`DESIGN.md` is the specification for one reference. `MY_STYLE.md` is the reusable taste you choose to carry to another project. The current project's written requirements outrank this file.

## What becomes a preference

| Action | Meaning |
| --- | --- |
| Save a reference | Interest. It is not a rule. |
| Favorite | Interest in that design's domain. |
| Lock a rule | A decision for that collection. It is not copied into global taste. |
| Accept a selected proposal | A collection-scoped choice. |
| Leave a proposal unselected | No dislike is recorded. |
| Search or open a design from an agent | Not evidence of taste. |
| Add preference, Avoid, or the feedback buttons | Explicit. These outrank saved rules. |

Domains stay separate: web, photography, illustration, branding, editorial, and presentation. A dark interface preference and a bright product-photo preference can both exist. A project rule stays in the project scope.

The profile lists the statement, the evidence word, and how many times that statement was stored. It does not invent a percentage. When a domain has no explicit preference and no accepted rule, the line is insufficient evidence.

## Editing

Personal style can add, replace, or remove a statement, mark it required or flexible, and change its domain. An explicit statement is not overwritten when a later analysis is accepted. Removing a preference deletes that row. Deleting a reference drops it from the next profile. Excluding a reference from a shared collection drops it from the shared profile.

## Sharing

Collection sharing and personal-style sharing are separate. Both default to off. An external profile is built only from preferences you marked for sharing and from references whose collection is shared. Private notes and library paths are not written into `MY_STYLE.md`.

Older style tools stay hidden unless a server is started with `--style`. The 0.6.0 app does not offer that flag and does not include `resolve_design_context`. A shared profile is not part of the current product. Use the reference prompt and DESIGN.md.

## Agent use

1. Read the project's own design requirements.
2. Ask for the personal style of the matching domain.
3. Search related shared references. The default answer is a summary.
4. Open a design contract only for the references the task needs.
5. Apply the project requirements first, then the shared preferences.
6. Save a result back into OpenYourDesign and leave explicit feedback if you want that result to count next time.

Example: “Use my OpenYourDesign personal style to design a minimal developer tool dashboard. Retrieve relevant UI references and apply my preferred design rules.”

Feedback such as “Like this design”, “Too dense”, or “Use this style again” stores a preference event. It does not train or fine-tune a model.
