CREATE TABLE orders (
    id SERIAL PRIMARY KEY,
    cancelled BOOLEAN NOT NULL DEFAULT FALSE
);

CREATE TABLE order_lines (
    order_id INTEGER NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    "index" INTEGER NOT NULL,
    product_id INTEGER NOT NULL REFERENCES products(id),
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    PRIMARY KEY (order_id, "index")
);
