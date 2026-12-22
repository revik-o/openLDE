approve

follow-up:
1. docs/architecture/crates/compositor.md:97: "without the state `DrmSyncobjHandler::drm_syncobj_state` is `None` and the pre-commit hook returns at once" is stale since T-1163 and still is: without the state, `wait_for_pending_buffer` finds no acquire point and takes the `Interest::READ` path. The sentence should say that, so the explicit sync section describes the merged hook.
