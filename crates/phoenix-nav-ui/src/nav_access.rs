use phoenix_home_ui::state::NavState;

pub trait NavAccess {
    fn nav_ref(&self) -> &NavState;
    fn nav_ref_mut(&mut self) -> &mut NavState;
}
