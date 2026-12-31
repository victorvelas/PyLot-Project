use crate::models::project::{ALLOWED_PAGE_SIZES, DEFAULT_PAGE_SIZE};

pub fn normalize_page_size(page_size: usize) -> usize {
    if ALLOWED_PAGE_SIZES.contains(&page_size) {
        page_size
    } else {
        DEFAULT_PAGE_SIZE
    }
}

pub fn normalize_page(page: usize) -> usize {
    if page == 0 { 1 } else { page }
}

pub fn paginate<T>(items: Vec<T>, page: usize, page_size: usize) -> (Vec<T>, usize, usize, usize) {
    let page_size = normalize_page_size(page_size);
    let requested_page = normalize_page(page);
    let total = items.len();
    let total_pages = if total == 0 { 1 } else { total.div_ceil(page_size) };
    let current_page = requested_page.min(total_pages);
    let start = (current_page - 1) * page_size;

    let page_items = if start >= total {
        Vec::new()
    } else {
        items.into_iter().skip(start).take(page_size).collect()
    };

    (page_items, total, current_page, page_size)
}
