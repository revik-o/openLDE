use bon::Builder;

use crate::flag::Flag;

#[derive(Builder, Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ShortcutModifiers {
    #[builder(with = |pressed: bool| Flag::from(pressed), default)]
    logo: Flag,
    #[builder(with = |pressed: bool| Flag::from(pressed), default)]
    shift: Flag,
    #[builder(with = |pressed: bool| Flag::from(pressed), default)]
    control: Flag,
    #[builder(with = |pressed: bool| Flag::from(pressed), default)]
    alternate: Flag,
}
