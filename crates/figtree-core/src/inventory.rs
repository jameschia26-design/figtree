//! Inventory costing: FIFO, LIFO, average and specific identification, all in
//! exact integers. Quantities are thousandths of a unit, amounts are cents.
use crate::money::Cents;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, AddAssign, Sub, SubAssign};
use thiserror::Error;

/// Quantity in thousandths of a unit (1.5 units = 1_500). Integer so average
/// cost never needs a float.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub struct Qty(i64);

impl Qty {
    pub const ZERO: Qty = Qty(0);

    pub const fn from_thousandths(q: i64) -> Self {
        Qty(q)
    }

    pub const fn thousandths(self) -> i64 {
        self.0
    }

    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }
}

impl Add for Qty {
    type Output = Qty;
    fn add(self, o: Qty) -> Qty {
        Qty(self.0 + o.0)
    }
}

impl AddAssign for Qty {
    fn add_assign(&mut self, o: Qty) {
        self.0 += o.0;
    }
}

impl Sub for Qty {
    type Output = Qty;
    fn sub(self, o: Qty) -> Qty {
        Qty(self.0 - o.0)
    }
}

impl SubAssign for Qty {
    fn sub_assign(&mut self, o: Qty) {
        self.0 -= o.0;
    }
}

impl fmt::Display for Qty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:03}", self.0 / 1000, (self.0 % 1000).abs())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CostingMethod {
    Fifo,
    Lifo,
    Average,
    Specific,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    pub date: String,
    pub qty: Qty,
    pub cost: Cents,
    pub lot: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Issue {
    pub date: String,
    pub qty: Qty,
    pub cost: Cents,
    pub lot: Option<u32>,
}

/// A purchase lot, reduced as issues consume it. `cost` is the exact cost left
/// in the lot, so costing never loses or invents a cent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Lot {
    id: u32,
    qty: Qty,
    cost: Cents,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum InventoryError {
    #[error("quantity must be positive, got {0}")]
    InvalidQty(Qty),
    #[error("unknown item {0}")]
    UnknownItem(String),
    #[error("not enough stock: on hand {on_hand}, requested {requested}")]
    ShortStock { on_hand: Qty, requested: Qty },
    #[error("specific identification issue needs a receipt lot")]
    LotRequired,
    #[error("unknown lot {0}")]
    UnknownLot(u32),
    #[error("lot {lot} has {on_hand} left, requested {requested}")]
    ShortLot {
        lot: u32,
        on_hand: Qty,
        requested: Qty,
    },
}

/// One stocked item. Lots are issued in receipt order (FIFO) or reverse receipt
/// order (LIFO); back-dated entries therefore follow entry order, not document
/// date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub description: String,
    pub method: CostingMethod,
    pub on_hand: Qty,
    /// Exact cost still on hand.
    pub value: Cents,
    pub receipts: Vec<Receipt>,
    pub issues: Vec<Issue>,
    lots: Vec<Lot>,
    next_lot: u32,
}

impl Item {
    pub fn new(id: &str, description: &str, method: CostingMethod) -> Self {
        Self {
            id: id.into(),
            description: description.into(),
            method,
            on_hand: Qty::ZERO,
            value: Cents::ZERO,
            receipts: Vec::new(),
            issues: Vec::new(),
            lots: Vec::new(),
            next_lot: 1,
        }
    }

    /// Rounded unit cost for display only. The stored `value` stays exact.
    pub fn unit_cost(&self) -> Cents {
        if self.on_hand.thousandths() == 0 {
            Cents::ZERO
        } else {
            round_div(
                self.value.cents() as i128 * 1000,
                self.on_hand.thousandths() as i128,
            )
        }
    }

    /// Record a purchase and return its lot id (used by specific identification).
    pub fn receive(&mut self, date: &str, qty: Qty, cost: Cents) -> Result<u32, InventoryError> {
        if qty.thousandths() <= 0 {
            return Err(InventoryError::InvalidQty(qty));
        }
        let id = self.next_lot;
        self.next_lot += 1;
        self.lots.push(Lot { id, qty, cost });
        self.on_hand += qty;
        self.value += cost;
        self.receipts.push(Receipt {
            date: date.into(),
            qty,
            cost,
            lot: id,
        });
        Ok(id)
    }

    /// Record a sale and return its cost of goods sold.
    pub fn issue(
        &mut self,
        date: &str,
        qty: Qty,
        lot: Option<u32>,
    ) -> Result<Cents, InventoryError> {
        if qty.thousandths() <= 0 {
            return Err(InventoryError::InvalidQty(qty));
        }
        if qty > self.on_hand {
            return Err(InventoryError::ShortStock {
                on_hand: self.on_hand,
                requested: qty,
            });
        }
        let cost = match self.method {
            CostingMethod::Fifo => self.consume_lots(qty, false)?,
            CostingMethod::Lifo => self.consume_lots(qty, true)?,
            CostingMethod::Average => {
                let cost = take_cost(self.value, qty, self.on_hand);
                self.value -= cost;
                cost
            }
            CostingMethod::Specific => {
                let lot_id = lot.ok_or(InventoryError::LotRequired)?;
                let lot = self
                    .lots
                    .iter_mut()
                    .find(|l| l.id == lot_id)
                    .ok_or(InventoryError::UnknownLot(lot_id))?;
                if qty > lot.qty {
                    return Err(InventoryError::ShortLot {
                        lot: lot_id,
                        on_hand: lot.qty,
                        requested: qty,
                    });
                }
                let cost = take_cost(lot.cost, qty, lot.qty);
                lot.qty -= qty;
                lot.cost -= cost;
                self.value -= cost;
                cost
            }
        };
        self.on_hand -= qty;
        self.issues.push(Issue {
            date: date.into(),
            qty,
            cost,
            lot,
        });
        Ok(cost)
    }

    fn consume_lots(&mut self, qty: Qty, reverse: bool) -> Result<Cents, InventoryError> {
        let mut left = qty;
        let mut cost = Cents::ZERO;
        let count = self.lots.len();
        for n in 0..count {
            if left.is_zero() {
                break;
            }
            let i = if reverse { count - 1 - n } else { n };
            let lot = &mut self.lots[i];
            if lot.qty.is_zero() {
                continue;
            }
            let take = if left < lot.qty { left } else { lot.qty };
            let part = take_cost(lot.cost, take, lot.qty);
            lot.qty -= take;
            lot.cost -= part;
            cost += part;
            left -= take;
        }
        self.value -= cost;
        Ok(cost)
    }
}

/// Round half up: a partial take costs `round(total_cost * taken / total_qty)`.
/// The unrounded remainder stays in the lot or running value, so
/// value = receipts - COGS holds exactly for every method.
fn take_cost(total: Cents, taken: Qty, qty: Qty) -> Cents {
    round_div(
        total.cents() as i128 * taken.thousandths() as i128,
        qty.thousandths() as i128,
    )
}

fn round_div(num: i128, den: i128) -> Cents {
    if den == 0 {
        return Cents::ZERO;
    }
    let half = den / 2;
    let rounded = if num >= 0 {
        (num + half) / den
    } else {
        (num - half) / den
    };
    Cents::from_cents(rounded as i64)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemValuation {
    pub id: String,
    pub description: String,
    pub qty: Qty,
    pub value: Cents,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Valuation {
    pub items: Vec<ItemValuation>,
    pub qty: Qty,
    pub value: Cents,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Inventory {
    pub items: Vec<Item>,
}

impl Inventory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, item: Item) {
        self.items.push(item);
    }

    pub fn item(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }

    pub fn item_mut(&mut self, id: &str) -> Result<&mut Item, InventoryError> {
        self.items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or_else(|| InventoryError::UnknownItem(id.into()))
    }

    pub fn receive(
        &mut self,
        item: &str,
        date: &str,
        qty: Qty,
        cost: Cents,
    ) -> Result<u32, InventoryError> {
        self.item_mut(item)?.receive(date, qty, cost)
    }

    pub fn issue(
        &mut self,
        item: &str,
        date: &str,
        qty: Qty,
        lot: Option<u32>,
    ) -> Result<Cents, InventoryError> {
        self.item_mut(item)?.issue(date, qty, lot)
    }

    /// Qty and exact value per item and in total. Because each issue removes its
    /// cost from the same running value, this always equals receipts - COGS.
    pub fn valuation(&self) -> Valuation {
        let mut out = Valuation::default();
        for item in &self.items {
            out.items.push(ItemValuation {
                id: item.id.clone(),
                description: item.description.clone(),
                qty: item.on_hand,
                value: item.value,
            });
            out.qty += item.on_hand;
            out.value += item.value;
        }
        out
    }
}
