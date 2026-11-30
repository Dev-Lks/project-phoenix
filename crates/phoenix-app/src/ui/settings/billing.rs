use parking_lot::RwLock;
use serde_json::Value;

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

pub const POLICY_GIFT: u64 = 2;
pub const POLICY_IN_GAME: u64 = 5;

fn parse_refund(v: &Value) -> Option<Refund> {
    let r = v.get("refund").filter(|r| r.is_object())?;
    let window = r.get("window").filter(|w| w.is_object()).map(|w| {
        (w.get("days").and_then(Value::as_u64).unwrap_or(0), w.get("days_since_purchase").and_then(Value::as_u64).unwrap_or(0))
    });
    Some(Refund { policy: r.get("policy").and_then(Value::as_u64).unwrap_or(0), eligible: r.get("eligible").and_then(Value::as_bool) == Some(true), window })
}

pub const FIRST_PAGE: u32 = 30;
pub const NEXT_PAGE: u32 = 10;
pub const PER_PAGE: usize = 10;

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

static DATA: RwLock<Option<Billing>> = RwLock::new(None);

pub fn get() -> Option<Billing> {
    DATA.read().clone()
}

pub fn set(b: Billing) {
    *DATA.write() = Some(b);
}

pub fn fetch(app: &crate::app::PhoenixApp, cx: &mut gpui::Context<crate::app::PhoenixApp>) {
    if DATA.read().is_some() {
        return;
    }
    let fut = app.backend.billing();
    cx.spawn(async move |this, cx| {
        if let Ok(Some(b)) = fut.await {
            set(b);
            let _ = this.update(cx, |_, cx| cx.notify());
        }
    })
    .detach();
}

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or_default().to_owned()
}

pub fn parse_sources(v: &Value) -> Vec<Source> {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|p| {
            let ty = p.get("type").and_then(Value::as_u64).unwrap_or(0);
            let (brand, sub) = if ty == 2 {
                ("PayPal".to_owned(), s(p, "email"))
            } else {
                let mut b = s(p, "brand");
                if let Some(f) = b.get(0..1) {
                    b = f.to_uppercase() + &b[1..];
                }
                (b, format!("•••• {}", s(p, "last_4")))
            };
            Source { brand, sub, default: p.get("default").and_then(Value::as_bool).unwrap_or(false) }
        })
        .collect()
}

pub fn source_country(v: &Value, fallback: Option<String>) -> Option<String> {
    let arr = v.as_array()?;
    let pick = arr.iter().find(|p| p.get("default").and_then(Value::as_bool) == Some(true)).or(arr.first());
    pick.and_then(|p| p.get("billing_address")?.get("country")?.as_str().map(str::to_owned)).or(fallback)
}

pub fn mark_default(mut v: Vec<Source>) -> Vec<Source> {
    if v.len() == 1 {
        v[0].default = true;
    }
    v
}

fn group(n: u64) -> String {
    let d = n.to_string();
    let mut out = String::new();
    for (i, ch) in d.chars().enumerate() {
        if i > 0 && (d.len() - i).is_multiple_of(3) {
            out.push('\u{202f}');
        }
        out.push(ch);
    }
    out
}

fn money(amount: i64, cur: &str) -> String {
    if cur.len() != 3 {
        return if amount < 0 { format!("-{}", group(amount.unsigned_abs())) } else { group(amount as u64) };
    }
    let sign = if amount < 0 { "-" } else { "" };
    let a = amount.unsigned_abs();
    match cur {
        "eur" => format!("{sign}{},{:02}\u{a0}€", a / 100, a % 100),
        "gbp" => format!("{sign}£{}.{:02}", a / 100, a % 100),
        _ => format!("{sign}${}.{:02}", a / 100, a % 100),
    }
}

fn int(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

fn source_label(p: &Value) -> Option<String> {
    let src = p.get("payment_source")?;
    if src.get("type").and_then(Value::as_u64) == Some(2) {
        return Some("PayPal".to_owned());
    }
    let mut b = s(src, "brand");
    if let Some(f) = b.get(0..1) {
        b = f.to_uppercase() + &b[1..];
    }
    Some(b)
}

pub fn parse_receipt(p: &Value) -> Payment {
    let date = chrono::DateTime::parse_from_rfc3339(&s(p, "created_at")).map(|d| d.format("%m/%d/%Y").to_string()).unwrap_or_default();
    let cur = s(p, "currency").to_lowercase();
    let orbs = cur.len() != 3;
    let net = p.get("net").map(|_| int(p, "net")).unwrap_or_else(|| int(p, "amount") - int(p, "amount_refunded"));
    let total = p.get("total").map(|_| int(p, "total")).unwrap_or_else(|| int(p, "amount"));
    let refunded = int(p, "amount_refunded");
    let icon = match p.get("icon").and_then(Value::as_u64) {
        Some(1) => ReceiptIcon::Nitro,
        Some(2) => ReceiptIcon::NitroBasic,
        Some(4 | 5) => ReceiptIcon::Application,
        _ => ReceiptIcon::Shop,
    };
    let description = if p.get("guild_product").and_then(|g| g.get("delisted")).and_then(Value::as_bool) == Some(true) {
        crate::t!("sp.bl.delisted").to_string()
    } else {
        let d = s(p, "description");
        if d.is_empty() { p.get("sku").and_then(|k| k.get("name")).and_then(Value::as_str).unwrap_or_default().to_owned() } else { d }
    };
    let id = s(p, "id");
    let source = p.get("payments").and_then(Value::as_array).and_then(|l| l.iter().find(|x| s(x, "id") == id).or(l.first())).and_then(source_label);
    let gift = p.get("is_gift").and_then(Value::as_bool) == Some(true)
        || p.get("subscription").and_then(|x| x.get("type")).and_then(Value::as_u64) == Some(2);
    Payment {
        date,
        description,
        amount: money(net, &cur),
        orbs,
        icon,
        gift,
        subtotal: p.get("subtotal").and_then(Value::as_i64).map(|v| money(v, &cur)),
        tax: money(int(p, "tax"), &cur),
        total: money(total, &cur),
        refunded: (refunded > 0).then(|| money(-refunded, &cur)),
        source,
        refund: parse_refund(p),
        id,
    }
}

pub fn parse_history(v: &Value) -> History {
    let receipts = v.get("receipts").and_then(Value::as_array).or_else(|| v.as_array()).into_iter().flatten().map(parse_receipt).collect();
    let cursor = v.get("cursor").and_then(Value::as_str).map(str::to_owned);
    History { receipts, cursor }
}

pub fn parse_payments(v: &Value) -> Vec<Payment> {
    parse_history(v).receipts
}

pub fn history_path(before: Option<&str>, limit: u32) -> String {
    match before {
        Some(c) => format!("/users/@me/billing/history?before={c}&limit={limit}"),
        None => format!("/users/@me/billing/history?limit={limit}"),
    }
}

pub fn num_pages(n: usize) -> usize {
    n.div_ceil(PER_PAGE).max(1)
}

pub fn page(list: &[Payment], i: usize) -> &[Payment] {
    let a = (i * PER_PAGE).min(list.len());
    &list[a..((i + 1) * PER_PAGE).min(list.len())]
}

pub fn wants_more(i: usize, n: usize) -> bool {
    i + 2 >= num_pages(n)
}

static PAGE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static OPEN: RwLock<Option<String>> = RwLock::new(None);
static LOADING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn current_page() -> usize {
    PAGE.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn is_open(id: &str) -> bool {
    OPEN.read().as_deref() == Some(id)
}

pub fn toggle(id: &str) {
    let mut o = OPEN.write();
    *o = if o.as_deref() == Some(id) { None } else { Some(id.to_owned()) };
}

pub fn go_to(i: usize, app: &crate::app::PhoenixApp, cx: &mut gpui::Context<crate::app::PhoenixApp>) {
    use std::sync::atomic::Ordering;
    PAGE.store(i, Ordering::Relaxed);
    let Some(b) = get() else { return };
    if !wants_more(i, b.payments.len()) || LOADING.load(Ordering::Relaxed) {
        return;
    }
    let Some(cursor) = b.cursor.clone() else { return };
    LOADING.store(true, Ordering::Relaxed);
    let fut = app.backend.billing_history(Some(cursor), NEXT_PAGE);
    cx.spawn(async move |this, cx| {
        let res = fut.await;
        LOADING.store(false, Ordering::Relaxed);
        if let Ok(Some(h)) = res {
            if let Some(b) = DATA.write().as_mut() {
                b.payments.extend(h.receipts);
                b.cursor = h.cursor;
            }
            let _ = this.update(cx, |_, cx| cx.notify());
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn reads_the_billing_history_receipts() {
        let v = json!({"cursor": "c1", "receipts": [
            {"id": "9", "created_at": "2026-11-29T22:23:20+00:00", "currency": "eur", "is_gift": false, "status": 2, "icon": 1,
             "description": "Nitro mensuel", "subtotal": 833, "tax": 166, "total": 999, "amount_refunded": 999, "net": 0,
             "refund": {"policy": 1, "eligible": false, "window": {"days": 14, "days_since_purchase": 70}},
             "payments": [{"id": "9", "payment_source": {"type": 1, "brand": "visa"}}]},
            {"id": "8", "created_at": "2026-11-28T10:00:00+00:00", "currency": "discord_orb", "is_gift": true, "icon": 3,
             "description": "", "sku": {"name": "Brouillard magique"}, "tax": 0, "total": 1200, "amount_refunded": 0, "net": 1200, "payments": []}
        ]});
        let h = super::parse_history(&v);
        assert_eq!(h.cursor.as_deref(), Some("c1"));
        let a = &h.receipts[0];
        assert_eq!((a.icon, a.amount.as_str(), a.total.as_str()), (super::ReceiptIcon::Nitro, "0,00\u{a0}€", "9,99\u{a0}€"));
        assert_eq!(a.subtotal.as_deref(), Some("8,33\u{a0}€"));
        assert_eq!(a.refunded.as_deref(), Some("-9,99\u{a0}€"));
        assert_eq!(a.source.as_deref(), Some("Visa"));
        assert_eq!(a.refund, Some(super::Refund { policy: 1, eligible: false, window: Some((14, 70)) }));
        let b = &h.receipts[1];
        assert!(b.orbs && b.gift && b.refund.is_none());
        assert_eq!((b.description.as_str(), b.amount.as_str(), b.icon), ("Brouillard magique", "1\u{202f}200", super::ReceiptIcon::Shop));
    }

    #[test]
    fn pages_ten_receipts_and_fetches_two_pages_ahead() {
        let list = vec![super::Payment::default(); 30];
        assert_eq!(super::num_pages(30), 3);
        assert_eq!(super::history_path(None, 30), "/users/@me/billing/history?limit=30");
        assert_eq!(super::history_path(Some("c"), 10), "/users/@me/billing/history?before=c&limit=10");
        assert_eq!(super::num_pages(0), 1);
        assert_eq!(super::page(&list, 2).len(), 10);
        assert!(super::page(&list, 5).is_empty());
        assert!(!super::wants_more(0, 30));
        assert!(super::wants_more(1, 30));
    }

    #[test]
    fn parses_sources_and_payments() {
        let s = super::parse_sources(&json!([{"type": 2, "email": "a@b.c", "default": true}, {"type": 1, "brand": "visa", "last_4": "4242"}]));
        assert_eq!(s[0].brand, "PayPal");
        assert!(s[0].default);
        assert_eq!(s[1].sub, "•••• 4242");
        assert_eq!(s[1].brand, "Visa");
        let p = super::parse_payments(&json!([{"created_at": "2026-10-18T10:00:00+00:00", "amount": 4100, "amount_refunded": 0, "currency": "discord_orb", "description": "x"}]));
        assert_eq!(p[0].date, "10/18/2026");
        assert_eq!(p[0].amount, "4\u{202f}100");
        assert!(p[0].orbs);
    }
}
