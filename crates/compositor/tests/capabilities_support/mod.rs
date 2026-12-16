pub fn listed_capabilities(events: &[Vec<u8>]) -> Vec<Vec<u32>> {
    events
        .iter()
        .map(|bytes| {
            let mut capabilities: Vec<u32> = bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|chunk| u32::from_ne_bytes(*chunk))
                .collect();
            capabilities.sort_unstable();
            capabilities
        })
        .collect()
}
