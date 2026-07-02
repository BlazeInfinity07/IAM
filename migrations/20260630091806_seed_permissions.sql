-- Seed baseline permissions
INSERT INTO permissions (name) VALUES
('user:create'),
('user:update'),
('user:delete'),
('organization:create'),
('organization:update'),
('organization:delete'),
('role:create'),
('role:assign'),
('role:delete'),
('session:create'),
('session:revoke'),
('apikey:create'),
('apikey:delete'),
('audit:view');