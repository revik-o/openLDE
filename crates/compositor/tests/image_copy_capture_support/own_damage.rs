use bon::Builder;

use super::second_output::{grow_placed, start_pair_scene, window_spot};
use super::{CaptureClient, ClientResult, FrameOutcome, SECOND_SIZE, damage_covers};

type Coverage = (bool, bool, bool);

#[derive(Debug, PartialEq, Eq, Builder)]
pub struct OwnDamage {
    pub next_frame: Coverage,
    pub new_session_frame: Coverage,
    pub new_session_next_frame: Coverage,
    pub skipped_frames: (bool, bool),
}

impl OwnDamage {
    pub fn expected() -> Self {
        Self::builder()
            .next_frame((true, false, false))
            .new_session_frame((true, true, true))
            .new_session_next_frame((false, true, false))
            .skipped_frames((true, true))
            .build()
    }
}

fn coverage(outcome: &FrameOutcome, spots: [(u32, u32); 2]) -> Coverage {
    let (width, height) = SECOND_SIZE;
    let damage = outcome.damage();
    let [first, second] = spots;
    (
        damage_covers(damage, first),
        damage_covers(damage, second),
        damage_covers(damage, (0, 0)) && damage_covers(damage, (width - 1, height - 1)),
    )
}

pub fn observe_own_damage(name: &str) -> ClientResult<OwnDamage> {
    let (running, mut client, [first, second]) =
        start_pair_scene(name).ok_or("start the scene with two windows on the second output")?;
    let spots = [
        window_spot(&running, &first).ok_or("the first window lies on the second output")?,
        window_spot(&running, &second).ok_or("the second window lies on the second output")?,
    ];
    let mut earlier = CaptureClient::connect_to_output(running.socket_path(), 1)?;
    let shape = earlier.constraints().full_shape().ok_or("a shm format")?;
    earlier.capture(shape)?;
    grow_placed(&running, &mut client, &first).ok_or("the first window must grow")?;
    let next_frame = coverage(&earlier.capture(shape)?, spots);
    let mut later = CaptureClient::connect_to_output(running.socket_path(), 1)?;
    let new_session_frame = coverage(&later.capture(shape)?, spots);
    grow_placed(&running, &mut client, &second).ok_or("the second window must grow")?;
    let new_session_next_frame = coverage(&later.capture(shape)?, spots);
    let (first_spot, second_spot, _) = coverage(&earlier.capture(shape)?, spots);
    Ok(OwnDamage::builder()
        .next_frame(next_frame)
        .new_session_frame(new_session_frame)
        .new_session_next_frame(new_session_next_frame)
        .skipped_frames((first_spot, second_spot))
        .build())
}
