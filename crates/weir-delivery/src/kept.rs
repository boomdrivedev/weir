//! The calls that give the records that stay, in the current majors:
//! `trim`, of a deliverer's complete deliveries
//! (a-trim-keeps-each-readers-position-and-the-logs-last-sequence-number), and
//! `upgrade`, of a log of the earlier majors
//! (an-earlier-logs-positions-end-each-readers-unbroken-run). Each
//! answers from the records alone, and writes none
//! (the-delivery-calls-are-functions-over-records-and-times).

use std::collections::HashSet;

use crate::calls::Refusal;
use crate::log::Log;
use crate::record::Record;
use crate::text::Key;

/// `trim`: the records that stay once the deliverer trims the complete
/// deliveries under `keys`, in the current majors and in the order given
/// (a-trim-keeps-each-readers-position-and-the-logs-last-sequence-number): every
/// record but each delivery under a key given with its dispatches, and
/// each confirmation that a later one of its reader passed. Each reader's
/// position and the log's last sequence number stay, so `record` never gives a
/// sequence number twice. A record every call passes over is left out, as `upgrade`
/// leaves it out. It is refused naming `keys`, and the key, where a key is
/// out of its shape, no delivery is under it, or its delivery is not complete,
/// naming then a reader whose position lies before it; and naming `sequence`
/// where the records hold two deliveries under one sequence number and two keys.
pub fn trim(records: &[Record], keys: &[&str]) -> Result<Vec<Record>, Refusal> {
    let keys = keys
        .iter()
        .map(|text| {
            Key::parse(text).map_err(|refused| {
                Refusal::new(
                    "keys",
                    format!("`{}`: {}", text.escape_debug(), refused.reason),
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let log = Log::read(records)?;
    for key in &keys {
        let delivery = log.delivery(key).ok_or_else(|| {
            Refusal::new("keys", format!("no delivery is recorded under `{key}`"))
        })?;
        let before = delivery
            .readers()
            .iter()
            .find(|reader| log.confirmed(delivery, reader).is_none());
        if let Some(reader) = before {
            return Err(Refusal::new(
                "keys",
                format!(
                    "`{key}` is not complete: the position of `{reader}` lies before it, at {}",
                    log.position(reader)
                        .map_or(0, |position| position.sequence.get())
                ),
            ));
        }
    }
    let gone: HashSet<&Key> = keys.iter().collect();
    Ok(log
        .current()
        .filter(|(at, record)| match record {
            Record::Delivery(delivery) => !gone.contains(delivery.key()),
            Record::Dispatch(dispatch) => !gone.contains(&dispatch.key),
            Record::Confirmation(_) => log.is_position(*at),
            _ => true,
        })
        .map(|(_, record)| record)
        .collect())
}

/// `upgrade`: the records in the current majors, in the order given
/// (an-earlier-logs-positions-end-each-readers-unbroken-run): each
/// `weir-delivery/1` first under its key as a `weir-delivery/2` with the
/// sequence number every call reads it with; each reader's `weir-confirmation/1`
/// records as one `weir-confirmation/2` of the position they give, in the
/// place of the one it is read from; and every other record as given. A
/// record every call passes over is left out: a later delivery under a
/// held key, and each `weir-confirmation/1` that gives no position. Every
/// call answers alike over the records and over what it gives. A
/// deliverer that drops or moves a record of an earlier major by itself
/// writes what it gives first. It is refused naming `sequence` where the
/// records hold two deliveries under one sequence number and two keys.
pub fn upgrade(records: &[Record]) -> Result<Vec<Record>, Refusal> {
    let log = Log::read(records)?;
    Ok(log.current().map(|(_, record)| record).collect())
}
