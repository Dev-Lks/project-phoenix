#[derive(Clone, Debug, Default, PartialEq)]
pub struct Source {
    pub brand: String,
    pub sub: String,
    pub default: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReceiptIcon {
    Nitro,
    NitroBasic,
    #[default]
    Shop,
    Application,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Payment {
    pub id: String,
    pub date: String,
    pub description: String,
    pub amount: String,
    pub orbs: bool,
    pub icon: ReceiptIcon,
    pub gift: bool,
    pub subtotal: Option<String>,
    pub tax: String,
    pub total: String,
    pub refunded: Option<String>,
    pub source: Option<String>,
    pub refund: Option<Refund>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Refund {
    pub policy: u64,
    pub eligible: bool,
    pub window: Option<(u64, u64)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct History {
    pub receipts: Vec<Payment>,
    pub cursor: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Billing {
    pub country: Option<String>,
    pub sources: Vec<Source>,
    pub payments: Vec<Payment>,
    pub cursor: Option<String>,
    pub failed: bool,
}
