-- Materialize sets of primary keys once per report on the caller's transaction.
-- Membership tests deliberately do not multiply shared facts by the number of paths.
CREATE TEMP TABLE IF NOT EXISTS selected_goals(id TEXT PRIMARY KEY,area_id TEXT);
CREATE TEMP TABLE IF NOT EXISTS selected_nodes(id TEXT PRIMARY KEY);
CREATE TEMP TABLE IF NOT EXISTS selected_projects(id TEXT PRIMARY KEY);
CREATE TEMP TABLE IF NOT EXISTS selected_tasks(id TEXT PRIMARY KEY);
CREATE TEMP TABLE IF NOT EXISTS selected_resources(id TEXT PRIMARY KEY);
CREATE TEMP TABLE IF NOT EXISTS selected_sessions(id TEXT PRIMARY KEY,area TEXT);
CREATE TEMP TABLE IF NOT EXISTS selected_reviews(id TEXT PRIMARY KEY);
CREATE TEMP TABLE IF NOT EXISTS selected_exams(id TEXT PRIMARY KEY);
CREATE TEMP TABLE IF NOT EXISTS selected_items(id TEXT PRIMARY KEY,area TEXT);
DELETE FROM selected_goals;
DELETE FROM selected_nodes;
DELETE FROM selected_projects;
DELETE FROM selected_tasks;
DELETE FROM selected_resources;
DELETE FROM selected_sessions;
DELETE FROM selected_reviews;
DELETE FROM selected_exams;
DELETE FROM selected_items;
