INSERT INTO orders (cancelled) VALUES
    (FALSE),
    (FALSE),
    (TRUE),
    (FALSE),
    (FALSE);

INSERT INTO order_lines (order_id, "index", product_id, quantity) VALUES
    -- Order 1
    (1, 1, 1, 1),
    (1, 2, 4, 2),
    (1, 3, 6, 1),

    -- Order 2
    (2, 1, 2, 1),
    (2, 2, 5, 1),

    -- Order 3 (cancelled)
    (3, 1, 3, 2),
    (3, 2, 7, 1),

    -- Order 4
    (4, 1, 8, 2),
    (4, 2, 6, 2),

    -- Order 5
    (5, 1, 1, 1),
    (5, 2, 2, 1),
    (5, 3, 4, 1);
