//! SQLite catalog derived from the item folders on disk.
//!
//! `metadata.json` stays the portable source of truth. This database can be
//! deleted and rebuilt, apart from the cost of extracting content again.

use forgetag_core::{ForgetagError, Result};
use forgetag_search::{fold, fts_query, matches_all, snippet, tokens};
use rusqlite::{params, Connection, OptionalExtension, Row, Transaction};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

const SCHEMA_VERSION: i32 = 1;
const MAX_SNIPPETS: usize = 100;
const SNIPPET_RADIUS: usize = 70;
const ITEM_COLUMNS: &str = "id, kind, source, title, date, tags, description, managed_path, \
     item_dir, created_at, content_stamp, content_size, content_hash, index_state, index_error";

const SCHEMA: &str = "
BEGIN;
CREATE TABLE items (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    source TEXT NOT NULL,
    title TEXT NOT NULL,
    date TEXT NOT NULL,
    tags TEXT NOT NULL,
    description TEXT NOT NULL,
    managed_path TEXT NOT NULL,
    item_dir TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    content_stamp TEXT NOT NULL,
    content_size INTEGER,
    content_hash TEXT,
    index_state TEXT NOT NULL DEFAULT 'pending',
    index_error TEXT,
    ocr_languages TEXT NOT NULL DEFAULT ''
);
CREATE INDEX items_created ON items(created_at DESC);
CREATE INDEX items_size ON items(content_size);
CREATE INDEX items_state ON items(index_state);
CREATE TABLE tags (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    folded TEXT NOT NULL UNIQUE
);
CREATE TABLE item_tags (
    item_id TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (item_id, tag_id)
) WITHOUT ROWID;
CREATE TABLE item_content (
    item_id TEXT PRIMARY KEY REFERENCES items(id) ON DELETE CASCADE,
    extracted TEXT NOT NULL,
    ocr TEXT NOT NULL
);
CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE VIRTUAL TABLE items_fts USING fts5(
    item_id UNINDEXED, title, tags, description, source, date, content,
    tokenize = 'unicode61 remove_diacritics 2'
);
PRAGMA user_version = 1;
COMMIT;
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemInput {
    pub id: String,
    pub kind: String,
    pub source: String,
    pub title: String,
    pub date: String,
    pub tags: String,
    pub description: String,
    pub managed_path: String,
    pub item_dir: String,
    pub created_at: i64,
    pub content_stamp: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemRow {
    pub item: ItemInput,
    pub content_size: Option<u64>,
    pub content_hash: Option<String>,
    pub index_state: String,
    pub index_error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct IndexResult {
    pub id: String,
    pub content_stamp: String,
    pub size: Option<u64>,
    pub hash: Option<String>,
    pub extracted: String,
    pub ocr: String,
    pub ocr_languages: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchMatch {
    pub id: String,
    pub snippet: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagCount {
    pub name: String,
    pub count: u32,
}

pub struct Catalog {
    conn: Connection,
}

fn db_err(err: rusqlite::Error) -> ForgetagError {
    ForgetagError::Internal(format!("Catalog error: {err}"))
}

fn parse_tags(value: &str) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    value
        .split(',')
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .filter_map(|tag| {
            let folded = fold(tag);
            seen.insert(folded.clone())
                .then(|| (tag.to_string(), folded))
        })
        .collect()
}

fn row_to_item(row: &Row<'_>) -> rusqlite::Result<ItemRow> {
    Ok(ItemRow {
        item: ItemInput {
            id: row.get(0)?,
            kind: row.get(1)?,
            source: row.get(2)?,
            title: row.get(3)?,
            date: row.get(4)?,
            tags: row.get(5)?,
            description: row.get(6)?,
            managed_path: row.get(7)?,
            item_dir: row.get(8)?,
            created_at: row.get(9)?,
            content_stamp: row.get(10)?,
        },
        content_size: row.get::<_, Option<i64>>(11)?.map(|size| size as u64),
        content_hash: row.get(12)?,
        index_state: row.get(13)?,
        index_error: row.get(14)?,
    })
}

fn write_tags(tx: &Transaction<'_>, item: &ItemInput) -> rusqlite::Result<()> {
    tx.execute("DELETE FROM item_tags WHERE item_id = ?1", [&item.id])?;

    for (name, folded) in parse_tags(&item.tags) {
        tx.execute(
            "INSERT INTO tags (name, folded) VALUES (?1, ?2) ON CONFLICT(folded) DO NOTHING",
            params![name, folded],
        )?;
        tx.execute(
            "INSERT OR IGNORE INTO item_tags (item_id, tag_id)
             SELECT ?1, id FROM tags WHERE folded = ?2",
            params![item.id, folded],
        )?;
    }

    Ok(())
}

fn write_fts(tx: &Transaction<'_>, id: &str) -> rusqlite::Result<()> {
    tx.execute("DELETE FROM items_fts WHERE item_id = ?1", [id])?;
    let row = tx
        .query_row(
            "SELECT i.title, i.tags, i.description, i.source, i.date,
                    COALESCE(c.extracted, ''), COALESCE(c.ocr, '')
             FROM items i LEFT JOIN item_content c ON c.item_id = i.id
             WHERE i.id = ?1",
            [id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                ))
            },
        )
        .optional()?;

    if let Some((title, tags, description, source, date, extracted, ocr)) = row {
        tx.execute(
            "INSERT INTO items_fts (item_id, title, tags, description, source, date, content)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id,
                fold(&title),
                fold(&tags),
                fold(&description),
                fold(&source),
                date,
                fold(&format!("{extracted}\n{ocr}")),
            ],
        )?;
    }

    Ok(())
}

impl Catalog {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|err| {
                ForgetagError::Internal(format!("Failed to create catalog folder: {err}"))
            })?;
        }

        Self::configure(Connection::open(path).map_err(db_err)?)
    }

    /// Opens the catalog, setting an unreadable file aside so it can be rebuilt
    /// from the item folders.
    pub fn open_or_rebuild(path: &Path) -> Result<Self> {
        match Self::open(path) {
            Ok(catalog) => Ok(catalog),
            Err(_) => {
                let stamp = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|duration| duration.as_millis())
                    .unwrap_or_default();
                for suffix in ["", "-wal", "-shm"] {
                    let current = format!("{}{suffix}", path.display());
                    if Path::new(&current).exists() {
                        let _ = fs::rename(&current, format!("{current}.corrupt-{stamp}"));
                    }
                }
                Self::open(path)
            }
        }
    }

    #[cfg(test)]
    fn in_memory() -> Result<Self> {
        Self::configure(Connection::open_in_memory().map_err(db_err)?)
    }

    fn configure(conn: Connection) -> Result<Self> {
        conn.busy_timeout(std::time::Duration::from_secs(5))
            .map_err(db_err)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA synchronous = NORMAL;",
        )
        .map_err(db_err)?;
        let version: i32 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(db_err)?;

        match version {
            0 => conn.execute_batch(SCHEMA).map_err(db_err)?,
            SCHEMA_VERSION => {}
            other => {
                return Err(ForgetagError::Internal(format!(
                    "Unsupported catalog version: {other}"
                )))
            }
        }

        Ok(Self { conn })
    }

    /// Makes the catalog match the scanned item folders.
    pub fn sync(&mut self, items: &[ItemInput]) -> Result<()> {
        let tx = self.conn.transaction().map_err(db_err)?;
        let wanted = items
            .iter()
            .map(|item| item.id.as_str())
            .collect::<HashSet<_>>();
        let existing = {
            let mut statement = tx.prepare("SELECT id FROM items").map_err(db_err)?;
            let rows = statement
                .query_map([], |row| row.get::<_, String>(0))
                .map_err(db_err)?;
            rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)?
        };

        for id in existing.iter().filter(|id| !wanted.contains(id.as_str())) {
            tx.execute("DELETE FROM items WHERE id = ?1", [id])
                .map_err(db_err)?;
            tx.execute("DELETE FROM items_fts WHERE item_id = ?1", [id])
                .map_err(db_err)?;
        }

        for item in items {
            let current = tx
                .query_row(
                    &format!("SELECT {ITEM_COLUMNS} FROM items WHERE id = ?1"),
                    [&item.id],
                    row_to_item,
                )
                .optional()
                .map_err(db_err)?;

            match current {
                Some(row) if row.item == *item => continue,
                Some(row) => {
                    tx.execute(
                        "UPDATE items SET kind = ?2, source = ?3, title = ?4, date = ?5, tags = ?6,
                             description = ?7, managed_path = ?8, item_dir = ?9, created_at = ?10,
                             content_stamp = ?11
                         WHERE id = ?1",
                        params![
                            item.id,
                            item.kind,
                            item.source,
                            item.title,
                            item.date,
                            item.tags,
                            item.description,
                            item.managed_path,
                            item.item_dir,
                            item.created_at,
                            item.content_stamp,
                        ],
                    )
                    .map_err(db_err)?;

                    if row.item.content_stamp != item.content_stamp {
                        tx.execute(
                            "UPDATE items SET content_size = NULL, content_hash = NULL,
                                 index_state = 'pending', index_error = NULL
                             WHERE id = ?1",
                            [&item.id],
                        )
                        .map_err(db_err)?;
                        tx.execute("DELETE FROM item_content WHERE item_id = ?1", [&item.id])
                            .map_err(db_err)?;
                    }
                }
                None => {
                    tx.execute(
                        "INSERT INTO items (id, kind, source, title, date, tags, description,
                             managed_path, item_dir, created_at, content_stamp)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                        params![
                            item.id,
                            item.kind,
                            item.source,
                            item.title,
                            item.date,
                            item.tags,
                            item.description,
                            item.managed_path,
                            item.item_dir,
                            item.created_at,
                            item.content_stamp,
                        ],
                    )
                    .map_err(db_err)?;
                }
            }

            write_tags(&tx, item).map_err(db_err)?;
            write_fts(&tx, &item.id).map_err(db_err)?;
        }

        tx.execute(
            "DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM item_tags)",
            [],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)
    }

    pub fn items(&self) -> Result<Vec<ItemRow>> {
        let mut statement = self
            .conn
            .prepare(&format!(
                "SELECT {ITEM_COLUMNS} FROM items ORDER BY created_at DESC, id DESC"
            ))
            .map_err(db_err)?;
        let rows = statement.query_map([], row_to_item).map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    }

    pub fn item(&self, id: &str) -> Result<ItemRow> {
        self.conn
            .query_row(
                &format!("SELECT {ITEM_COLUMNS} FROM items WHERE id = ?1"),
                [id],
                row_to_item,
            )
            .optional()
            .map_err(db_err)?
            .ok_or_else(|| ForgetagError::NotFound("Item not found.".to_string()))
    }

    /// Items that could be byte-identical to a source of `size` bytes,
    /// including items whose size is not known yet.
    pub fn duplicate_candidates(&self, size: u64) -> Result<Vec<ItemRow>> {
        let mut statement = self
            .conn
            .prepare(&format!(
                "SELECT {ITEM_COLUMNS} FROM items
                 WHERE content_size = ?1 OR content_size IS NULL"
            ))
            .map_err(db_err)?;
        let rows = statement
            .query_map([size as i64], row_to_item)
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    }

    pub fn tags(&self) -> Result<Vec<TagCount>> {
        let mut statement = self
            .conn
            .prepare(
                "SELECT t.name, COUNT(*) FROM tags t
                 JOIN item_tags it ON it.tag_id = t.id
                 GROUP BY t.id ORDER BY t.folded",
            )
            .map_err(db_err)?;
        let rows = statement
            .query_map([], |row| {
                Ok(TagCount {
                    name: row.get(0)?,
                    count: row.get(1)?,
                })
            })
            .map_err(db_err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)
    }

    pub fn search(&self, query: &str, selected_tags: &[String]) -> Result<Vec<SearchMatch>> {
        let items = self.items()?;
        let required = selected_tags
            .iter()
            .map(|tag| fold(tag.trim()))
            .collect::<Vec<_>>();
        let allowed = items
            .iter()
            .filter(|row| {
                let tags = parse_tags(&row.item.tags)
                    .into_iter()
                    .map(|(_, folded)| folded)
                    .collect::<HashSet<_>>();
                required.iter().all(|tag| tags.contains(tag))
            })
            .map(|row| (row.item.id.as_str(), row))
            .collect::<HashMap<_, _>>();
        let terms = tokens(query);
        let Some(fts) = fts_query(&terms) else {
            return Ok(items
                .iter()
                .filter(|row| allowed.contains_key(row.item.id.as_str()))
                .map(|row| SearchMatch {
                    id: row.item.id.clone(),
                    snippet: None,
                })
                .collect());
        };

        let ranked = {
            let mut statement = self
                .conn
                .prepare(
                    "SELECT item_id FROM items_fts WHERE items_fts MATCH ?1
                     ORDER BY bm25(items_fts, 0.0, 10.0, 6.0, 4.0, 2.0, 2.0, 1.0)",
                )
                .map_err(db_err)?;
            let rows = statement
                .query_map([fts], |row| row.get::<_, String>(0))
                .map_err(db_err)?;
            rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_err)?
        };

        let mut matches = Vec::new();
        let mut seen = HashSet::new();

        for id in ranked {
            let Some(row) = allowed.get(id.as_str()) else {
                continue;
            };
            let snippet = if matches.len() < MAX_SNIPPETS && !metadata_matches(row, &terms) {
                self.content_snippet(&id, &terms)?
            } else {
                None
            };
            seen.insert(id.clone());
            matches.push(SearchMatch { id, snippet });
        }

        // FTS matches whole tokens and prefixes. Keep the substring matching
        // users already rely on for metadata, such as "port" finding "report".
        for row in &items {
            if allowed.contains_key(row.item.id.as_str())
                && !seen.contains(&row.item.id)
                && metadata_matches(row, &terms)
            {
                matches.push(SearchMatch {
                    id: row.item.id.clone(),
                    snippet: None,
                });
            }
        }

        Ok(matches)
    }

    fn content_snippet(&self, id: &str, terms: &[String]) -> Result<Option<String>> {
        let (extracted, ocr) = self.content(id)?;
        Ok(snippet(&extracted, terms, SNIPPET_RADIUS)
            .or_else(|| snippet(&ocr, terms, SNIPPET_RADIUS)))
    }

    /// Extracted text and OCR text for an item.
    pub fn content(&self, id: &str) -> Result<(String, String)> {
        Ok(self
            .conn
            .query_row(
                "SELECT extracted, ocr FROM item_content WHERE item_id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(db_err)?
            .unwrap_or_default())
    }

    pub fn next_pending(&self) -> Result<Option<ItemRow>> {
        self.conn
            .query_row(
                &format!(
                    "SELECT {ITEM_COLUMNS} FROM items WHERE index_state = 'pending'
                     ORDER BY created_at DESC, id DESC LIMIT 1"
                ),
                [],
                row_to_item,
            )
            .optional()
            .map_err(db_err)
    }

    pub fn pending_count(&self) -> Result<u32> {
        self.conn
            .query_row(
                "SELECT COUNT(*) FROM items WHERE index_state = 'pending'",
                [],
                |row| row.get(0),
            )
            .map_err(db_err)
    }

    /// Stores extraction output unless the item changed while it was processed.
    pub fn store_index(&mut self, result: &IndexResult) -> Result<()> {
        let tx = self.conn.transaction().map_err(db_err)?;
        let state = if result.error.is_some() {
            "failed"
        } else {
            "complete"
        };
        let changed = tx
            .execute(
                "UPDATE items SET content_size = ?3, content_hash = ?4, index_state = ?5,
                     index_error = ?6, ocr_languages = ?7
                 WHERE id = ?1 AND content_stamp = ?2",
                params![
                    result.id,
                    result.content_stamp,
                    result.size.map(|size| size as i64),
                    result.hash,
                    state,
                    result.error,
                    result.ocr_languages,
                ],
            )
            .map_err(db_err)?;

        if changed > 0 {
            tx.execute(
                "INSERT OR REPLACE INTO item_content (item_id, extracted, ocr)
                 VALUES (?1, ?2, ?3)",
                params![result.id, result.extracted, result.ocr],
            )
            .map_err(db_err)?;
            write_fts(&tx, &result.id).map_err(db_err)?;
        }

        tx.commit().map_err(db_err)
    }

    pub fn requeue_all(&self) -> Result<()> {
        self.conn
            .execute(
                "UPDATE items SET index_state = 'pending', index_error = NULL",
                [],
            )
            .map(|_| ())
            .map_err(db_err)
    }

    /// Queues items that were not processed with the given OCR languages.
    pub fn requeue_for_ocr(&self, languages: &str) -> Result<()> {
        self.conn
            .execute(
                "UPDATE items SET index_state = 'pending', index_error = NULL
                 WHERE ocr_languages <> ?1 AND index_state <> 'pending'",
                [languages],
            )
            .map(|_| ())
            .map_err(db_err)
    }

    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        self.conn
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()
            .map_err(db_err)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn
            .execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                [key, value],
            )
            .map(|_| ())
            .map_err(db_err)
    }
}

fn metadata_matches(row: &ItemRow, terms: &[String]) -> bool {
    let item = &row.item;
    let haystack = fold(&format!(
        "{} {} {} {} {}",
        item.title, item.source, item.tags, item.description, item.date
    ));
    matches_all(&haystack, terms)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, title: &str, tags: &str) -> ItemInput {
        ItemInput {
            id: id.to_string(),
            kind: "file".to_string(),
            source: format!("/src/{id}.txt"),
            title: title.to_string(),
            date: "2026-11-21".to_string(),
            tags: tags.to_string(),
            description: String::new(),
            managed_path: format!("/lib/{id}/{id}.txt"),
            item_dir: format!("/lib/{id}"),
            created_at: 1,
            content_stamp: "1:1".to_string(),
        }
    }

    fn indexed(id: &str, extracted: &str, ocr: &str) -> IndexResult {
        IndexResult {
            id: id.to_string(),
            content_stamp: "1:1".to_string(),
            size: Some(10),
            hash: Some("hash".to_string()),
            extracted: extracted.to_string(),
            ocr: ocr.to_string(),
            ocr_languages: "tur+eng".to_string(),
            error: None,
        }
    }

    fn ids(matches: Vec<SearchMatch>) -> Vec<String> {
        matches.into_iter().map(|found| found.id).collect()
    }

    #[test]
    fn finds_ocr_text_with_turkish_folding() {
        let mut catalog = Catalog::in_memory().unwrap();
        catalog.sync(&[item("a", "Tarama", "")]).unwrap();
        catalog
            .store_index(&indexed("a", "", "IŞIK faturası"))
            .unwrap();

        let found = catalog.search("isik", &[]).unwrap();
        assert_eq!(found[0].id, "a");
        assert!(found[0].snippet.as_deref().unwrap().contains("IŞIK"));
    }

    #[test]
    fn keeps_substring_metadata_search() {
        let mut catalog = Catalog::in_memory().unwrap();
        catalog.sync(&[item("a", "Annual report", "")]).unwrap();
        assert_eq!(ids(catalog.search("port", &[]).unwrap()), vec!["a"]);
    }

    #[test]
    fn normalizes_tags_and_filters() {
        let mut catalog = Catalog::in_memory().unwrap();
        catalog
            .sync(&[item("a", "One", "İş, work, WORK"), item("b", "Two", "work")])
            .unwrap();

        let tags = catalog.tags().unwrap();
        assert_eq!(tags.len(), 2);
        assert_eq!(tags.iter().find(|tag| tag.name == "work").unwrap().count, 2);
        assert_eq!(
            ids(catalog.search("", &["iş".to_string()]).unwrap()),
            vec!["a"]
        );
    }

    #[test]
    fn sync_removes_items_tags_and_index_rows() {
        let mut catalog = Catalog::in_memory().unwrap();
        catalog.sync(&[item("a", "Gone", "old")]).unwrap();
        catalog.sync(&[]).unwrap();
        assert!(catalog.items().unwrap().is_empty());
        assert!(catalog.tags().unwrap().is_empty());
        assert!(catalog.search("gone", &[]).unwrap().is_empty());
    }

    #[test]
    fn changed_content_requeues_and_drops_old_text() {
        let mut catalog = Catalog::in_memory().unwrap();
        let mut current = item("a", "Doc", "");
        catalog.sync(std::slice::from_ref(&current)).unwrap();
        catalog.store_index(&indexed("a", "eski", "")).unwrap();
        assert_eq!(catalog.pending_count().unwrap(), 0);

        current.content_stamp = "2:2".to_string();
        catalog.sync(std::slice::from_ref(&current)).unwrap();
        assert_eq!(catalog.pending_count().unwrap(), 1);
        assert!(catalog.search("eski", &[]).unwrap().is_empty());
    }

    #[test]
    fn stale_index_result_is_ignored() {
        let mut catalog = Catalog::in_memory().unwrap();
        let mut current = item("a", "Doc", "");
        current.content_stamp = "2:2".to_string();
        catalog.sync(&[current]).unwrap();
        catalog.store_index(&indexed("a", "stale", "")).unwrap();
        assert_eq!(catalog.pending_count().unwrap(), 1);
    }

    #[test]
    fn unreadable_catalog_is_rebuilt() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("catalog.db");
        fs::write(&path, "this is not a database file at all").unwrap();
        let mut catalog = Catalog::open_or_rebuild(&path).unwrap();
        catalog.sync(&[item("a", "Doc", "")]).unwrap();
        assert_eq!(catalog.items().unwrap().len(), 1);
    }
}
