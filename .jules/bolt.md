## 2024-07-08 - [Optimize UI Update Loop]
**Learning:** Found a performance bottleneck in the `App::on_tick` where database queries were triggered 5 times per second when `is_searching` is true, regardless of input changes.
**Action:** Introduced internal cache fields (`last_search_query`, `last_selected_category`, `last_db_change`) in the `App` struct. Now, database fetches and calculation of statistics are correctly skipped unless an actual state change has occurred.
