use domain::{ContentItem, Order};
use std::cmp::{Ordering, Reverse};
use time::OffsetDateTime;

pub const SEARCH_LIMIT: i64 = 50;

pub fn arrange<R>(
    order: Order,
    mut ranked: Vec<(R, ContentItem)>,
    by_rank: impl FnMut(&(R, ContentItem), &(R, ContentItem)) -> Ordering,
) -> Vec<ContentItem> {
    match order {
        Order::Relevance => ranked.sort_by(by_rank),
        Order::Newest => ranked.sort_by_key(|hit| Reverse(hit.1.written_at())),
        Order::Oldest => ranked.sort_by_key(|hit| hit.1.written_at()),
    }
    ranked.truncate(SEARCH_LIMIT as usize);
    ranked.into_iter().map(|(_, item)| item).collect()
}

pub fn newest_first(mut dated: Vec<(OffsetDateTime, ContentItem)>, limit: u32) -> Vec<ContentItem> {
    dated.sort_by_key(|entry| Reverse(entry.0));
    dated.truncate(limit as usize);
    dated.into_iter().map(|(_, item)| item).collect()
}
