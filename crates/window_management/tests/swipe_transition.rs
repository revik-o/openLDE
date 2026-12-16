use std::time::Duration;

use openlde_window_management::{SwipeTransition, travel_share};

mod swipe_transition_support;

use swipe_transition_support::{assert_close, dragged, moment, samples_of, steady_events};

const TOLERANCE: f64 = 1e-9;
const SETTLED_TOLERANCE: f64 = 1e-3;

#[test]
fn half_the_touchpad_is_half_the_transition() {
    let half = travel_share(50.0, 100.0);
    let tenth = travel_share(10.0, 100.0);
    let small_touchpad_half = travel_share(20.0, 40.0);

    assert_close(half, 0.5, TOLERANCE);
    assert_close(tenth, 0.1, TOLERANCE);
    assert_close(small_touchpad_half, 0.5, TOLERANCE);
    assert_close(dragged(&[(10, half)]).shown(moment(10)), 0.5, TOLERANCE);
    assert_close(dragged(&[(10, tenth)]).shown(moment(10)), 0.1, TOLERANCE);
}

#[test]
fn release_continues_at_the_finger_velocity() {
    let mut transition = dragged(&steady_events(40, 10, 0.01));
    let before = transition.shown(moment(400));
    transition.release(moment(400));
    let after = transition.shown(moment(400));
    let later = transition.shown(Duration::from_micros(400_100));

    assert_close(before, 0.4, TOLERANCE);
    assert_close(after, before, TOLERANCE);
    assert_close((later - after) / 0.0001, 1.0, 0.05);
}

#[test]
fn slow_release_below_half_returns() {
    let mut transition = dragged(&steady_events(10, 200, 0.03));
    transition.release(moment(2000));
    let samples = samples_of(&transition, (2000, 4000, 50));

    assert_close(samples[0], 0.3, TOLERANCE);
    assert_close(samples[samples.len() - 1], 0.0, SETTLED_TOLERANCE);
    assert!(
        samples
            .windows(2)
            .all(|pair| pair[1] <= pair[0] + TOLERANCE),
        "a returning transition must only move back"
    );
}

#[test]
fn fast_flick_completes_below_half() {
    let mut transition = dragged(&steady_events(5, 20, 0.05));
    transition.release(moment(105));
    let samples = samples_of(&transition, (105, 1605, 25));

    assert_close(samples[0], 0.25, TOLERANCE);
    assert_close(samples[samples.len() - 1], 1.0, SETTLED_TOLERANCE);
    assert!(
        samples
            .windows(2)
            .all(|pair| pair[1] >= pair[0] - TOLERANCE),
        "a completing flick must only move forward"
    );
}

#[test]
fn keyboard_twin_plays_the_same_spring_from_rest() {
    let mut touchpad = dragged(&[(10, 0.5)]);
    touchpad.release(moment(500));
    let mut keyboard = SwipeTransition::default();
    keyboard.step_forward(moment(500));

    [20, 60, 100, 150, 250, 400].into_iter().for_each(|offset| {
        let from_keyboard = keyboard.shown(moment(500 + offset));
        let from_touchpad = touchpad.shown(moment(500 + offset));
        assert_close(1.0 - from_keyboard, 2.0 * (1.0 - from_touchpad), TOLERANCE);
    });
    assert!(keyboard.shown(moment(750)) > 0.98, "about 250 ms to arrive");
    assert!(keyboard.shown(moment(750)) < 1.0 + TOLERANCE);
    assert_close(keyboard.shown(moment(500)), 0.0, TOLERANCE);
}

#[test]
fn second_press_retargets_without_a_jump() {
    let mut transition = SwipeTransition::default();
    transition.step_forward(moment(0));
    let position_before = transition.shown(moment(100));
    let speed_before = (position_before - transition.shown(Duration::from_micros(99_900))) / 0.0001;
    transition.step_forward(moment(100));
    let position_after = transition.shown(moment(100));
    let speed_after = (transition.shown(Duration::from_micros(100_100)) - position_after) / 0.0001;

    assert_close(position_after, position_before, TOLERANCE);
    assert_close(speed_after, speed_before, 0.2);
    assert_close(transition.shown(moment(3000)), 2.0, SETTLED_TOLERANCE);
}

#[test]
fn fingers_catch_a_running_animation() {
    let mut transition = SwipeTransition::default();
    transition.step_forward(moment(0));
    let running = transition.shown(moment(100));
    transition.begin(moment(100));
    let caught = transition.shown(moment(100));
    transition.travel(0.1, moment(116));

    assert!(running > 0.5 && running < 1.0, "the animation is under way");
    assert_close(caught, running, TOLERANCE);
    assert_close(transition.shown(moment(116)), running + 0.1, TOLERANCE);
    assert!(!transition.is_at_rest(moment(116)));
}

#[test]
fn progress_between_events_is_interpolated_for_the_frame_time() {
    let transition = dragged(&[(16, 0.1), (32, 0.1)]);

    assert_close(transition.shown(moment(24)), 0.15, TOLERANCE);
    assert_close(transition.shown(moment(20)), 0.125, TOLERANCE);
    assert_close(transition.shown(moment(32)), 0.2, TOLERANCE);
    assert_close(transition.shown(moment(40)), 0.2, TOLERANCE);
}

#[test]
fn one_gesture_moves_at_most_one_step() {
    let mut forward = dragged(&[(10, 3.0)]);
    let mut backward = dragged(&[(10, -3.0)]);
    let dragged_forward = forward.shown(moment(10));
    let dragged_backward = backward.shown(moment(10));
    forward.release(moment(20));
    backward.release(moment(20));

    assert!(dragged_forward <= 1.25 + TOLERANCE);
    assert!(dragged_backward >= -1.25 - TOLERANCE);
    assert_close(forward.shown(moment(2500)), 1.0, SETTLED_TOLERANCE);
    assert_close(backward.shown(moment(2500)), -1.0, SETTLED_TOLERANCE);
    assert!(forward.is_at_rest(moment(2500)));
}

#[test]
fn overshoot_up_to_ten_percent_is_shown_exactly() {
    [1.02, 1.05, 1.10, -0.05, -0.10]
        .into_iter()
        .for_each(|share| {
            let transition = dragged(&[(10, share)]);
            assert_close(transition.shown(moment(10)), share, TOLERANCE);
        });
}

#[test]
fn overshoot_never_shows_more_than_a_quarter_step() {
    let forward = [1.12, 1.2, 1.5, 2.0, 5.0, 50.0]
        .into_iter()
        .map(|share| dragged(&[(10, share)]).shown(moment(10)))
        .collect::<Vec<_>>();
    let backward = [-1.12, -1.2, -1.5, -2.0, -5.0, -50.0]
        .into_iter()
        .map(|share| dragged(&[(10, share)]).shown(moment(10)))
        .collect::<Vec<_>>();

    assert!(forward.iter().all(|shown| *shown <= 1.25 + TOLERANCE));
    assert!(forward.windows(2).all(|pair| pair[1] >= pair[0]));
    assert!(forward.iter().all(|shown| *shown > 1.1));
    assert!(backward.iter().all(|shown| *shown >= -1.25 - TOLERANCE));
    assert!(backward.windows(2).all(|pair| pair[1] <= pair[0]));
}

#[test]
fn release_after_overshoot_springs_back_to_the_end() {
    let mut transition = dragged(&[(10, 1.08)]);
    transition.release(moment(500));
    let samples = samples_of(&transition, (500, 2500, 25));

    assert_close(samples[0], 1.08, TOLERANCE);
    assert_close(samples[samples.len() - 1], 1.0, SETTLED_TOLERANCE);
    assert!(
        samples
            .iter()
            .all(|shown| *shown >= 1.0 - TOLERANCE && *shown <= 1.08 + TOLERANCE),
        "the spring only returns from the stretch"
    );
    assert!(
        samples
            .windows(2)
            .all(|pair| pair[1] <= pair[0] + TOLERANCE),
        "the stretch only shrinks"
    );
}

#[test]
fn keyboard_twin_never_overshoots() {
    let mut single = SwipeTransition::default();
    single.step_forward(moment(0));
    let mut double = SwipeTransition::default();
    double.step_forward(moment(0));
    double.step_forward(moment(120));
    let mut backward = SwipeTransition::default();
    backward.step_backward(moment(0));

    let single_samples = samples_of(&single, (0, 1500, 1));
    let double_samples = samples_of(&double, (0, 1500, 1));
    let backward_samples = samples_of(&backward, (0, 1500, 1));

    assert!(single_samples.iter().all(|shown| *shown <= 1.0 + TOLERANCE));
    assert!(double_samples.iter().all(|shown| *shown <= 2.0 + TOLERANCE));
    assert!(
        backward_samples
            .iter()
            .all(|shown| *shown >= -1.0 - TOLERANCE)
    );
    assert!(
        single_samples
            .windows(2)
            .all(|pair| pair[1] >= pair[0] - TOLERANCE)
    );
    assert!(
        double_samples
            .windows(2)
            .all(|pair| pair[1] >= pair[0] - TOLERANCE)
    );
}

#[test]
fn backward_swipe_past_half_goes_to_the_previous_step() {
    let mut transition = dragged(&steady_events(10, 200, -0.06));
    transition.release(moment(2000));

    assert_close(transition.shown(moment(2000)), -0.6, TOLERANCE);
    assert_close(transition.shown(moment(4000)), -1.0, SETTLED_TOLERANCE);
}

#[test]
fn fast_backward_flick_completes_backward() {
    let mut transition = dragged(&steady_events(5, 20, -0.05));
    transition.release(moment(105));
    let samples = samples_of(&transition, (105, 1605, 25));

    assert_close(samples[0], -0.25, TOLERANCE);
    assert_close(samples[samples.len() - 1], -1.0, SETTLED_TOLERANCE);
    assert!(
        samples
            .windows(2)
            .all(|pair| pair[1] <= pair[0] + TOLERANCE),
        "a backward flick must only move backward"
    );
}

#[test]
fn backward_overshoot_is_banded_past_one_step() {
    let exact = dragged(&[(10, -1.05)]).shown(moment(10));
    let stretched = dragged(&[(10, -1.5)]).shown(moment(10));
    let far = dragged(&[(10, -50.0)]).shown(moment(10));

    assert_close(exact, -1.05, TOLERANCE);
    assert!(stretched < -1.1 && stretched > -1.25 - TOLERANCE);
    assert!(far >= -1.25 - TOLERANCE && far < stretched);
}

#[test]
fn flick_back_toward_the_start_returns() {
    let mut events = steady_events(10, 70, 0.07);
    events.extend(
        steady_events(4, 20, -0.05)
            .into_iter()
            .map(|(time, share)| (700 + time, share)),
    );
    let mut transition = dragged(&events);
    transition.release(moment(785));

    assert_close(transition.shown(moment(785)), 0.5, TOLERANCE);
    assert_close(transition.shown(moment(3000)), 0.0, SETTLED_TOLERANCE);
}
