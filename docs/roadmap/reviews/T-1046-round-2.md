approve

follow-up:
1. crates/compositor/src/linux_dmabuf.rs:80: `answer_dmabuf_imports` calls `display.flush_clients()` on every event loop iteration, also when no import was waiting; flushing only after an import was answered keeps the idle loop from walking every client each wake-up.
