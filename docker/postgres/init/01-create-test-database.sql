-- Runs once, when the postgres volume is created. Tests use their own database and isolate
-- themselves further in a throw-away schema per test (shared::infra::postgres::testing).
CREATE DATABASE desenrola_test;
