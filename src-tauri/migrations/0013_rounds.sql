-- 轮数的默认放开（v1.4.3）：任务 40 → 100、ONE SHOT 12 → 24、子代理 24 → 48、member 40 → 80。
-- 界面设置（`ui`）里存着的还等于旧默认的（没改过）跟着升，站主改过的不动。
UPDATE app_settings SET value = json_set(value, '$.maxRounds', 100)
  WHERE key = 'ui' AND json_valid(value) AND json_extract(value, '$.maxRounds') = 40;
UPDATE app_settings SET value = json_set(value, '$.oneshotRounds', 24)
  WHERE key = 'ui' AND json_valid(value) AND json_extract(value, '$.oneshotRounds') = 12;
UPDATE app_settings SET value = json_set(value, '$.subagents.explorer.rounds', 48)
  WHERE key = 'ui' AND json_valid(value) AND json_extract(value, '$.subagents.explorer.rounds') = 24;
UPDATE app_settings SET value = json_set(value, '$.subagents.searcher.rounds', 48)
  WHERE key = 'ui' AND json_valid(value) AND json_extract(value, '$.subagents.searcher.rounds') = 24;
UPDATE app_settings SET value = json_set(value, '$.subagents.worker.rounds', 48)
  WHERE key = 'ui' AND json_valid(value) AND json_extract(value, '$.subagents.worker.rounds') = 24;
UPDATE app_settings SET value = json_set(value, '$.subagents.auditor.rounds', 48)
  WHERE key = 'ui' AND json_valid(value) AND json_extract(value, '$.subagents.auditor.rounds') = 24;
UPDATE app_settings SET value = json_set(value, '$.subagents.member.rounds', 80)
  WHERE key = 'ui' AND json_valid(value) AND json_extract(value, '$.subagents.member.rounds') = 40;
