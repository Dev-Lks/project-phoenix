use phoenix_model::Id;

#[derive(Clone, Debug, PartialEq)]
pub struct Affinity {
    pub user: Id,
    pub communication_rank: u32,
    pub communication_probability: f64,
    pub vc_probability: f64,
}
