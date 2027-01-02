## Build log

- Split when touched: Cycles' `scene_lights` (198 lines) now builds each light in `item_light` (with `portal_light`, `light_scale`, `light_shape` and `spot_layers`) and its copies in `with_copies`, in the same order, no behaviour change (branch split-scene-lights). Shadow Color in Cycles (#3289) is built on it.
