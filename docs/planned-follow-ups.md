# Planned follow-ups

## Shared row and panel painter (waraq-ui menus)

Menus today are drawn by `crates/ui-egui/src/floating.rs`. Their sizes, radii and colours are read from
the shared Waraq tokens (`waraq-egui-kit`), so a change to the shared look arrives with the next kit
revision. The planned next step is to draw the row and the panel with the shared `waraq-ui` menu
components instead, once that framework can be used without taking over the whole window. Not started.
