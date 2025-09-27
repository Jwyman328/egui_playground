#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Toggles {
    Basic,
    Advanced,
}
impl Toggles {
    pub fn as_str(&self) -> &'static str {
        match self {
            Toggles::Basic => "Basic",
            Toggles::Advanced => "Advanced",
        }
    }
}
pub struct HomePageState {
    pub welcome_message: String,
    pub toggle: Toggles,
}
// TODO set default values for HomePageState
