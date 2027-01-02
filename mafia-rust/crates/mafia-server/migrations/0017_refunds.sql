CREATE TABLE IF NOT EXISTS mafia.refund_requests (
    id bigserial PRIMARY KEY,
    order_id varchar(32) NOT NULL UNIQUE REFERENCES mafia.payment_orders(id),
    requested_by bigint NOT NULL REFERENCES mafia.profiles(telegram_id),
    status varchar(20) NOT NULL CHECK(status IN ('queued','sending','needs_review','refunded')),
    reserved boolean NOT NULL DEFAULT true,
    updated_at timestamptz NOT NULL DEFAULT now(),
    created_at timestamptz NOT NULL DEFAULT now()
);
INSERT INTO mafia.schema_versions(version) VALUES(17) ON CONFLICT DO NOTHING;
