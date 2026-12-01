-- 去掉「步骤」（v1.4.3）：接力时代留下的，一个任务只有一步、写了没人读。
DROP TABLE steps;
ALTER TABLE runs DROP COLUMN plan;
ALTER TABLE agent_events DROP COLUMN step_id;
