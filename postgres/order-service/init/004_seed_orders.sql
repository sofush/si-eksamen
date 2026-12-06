INSERT INTO orders (cancelled) VALUES
    (FALSE),
    (FALSE),
    (TRUE),
    (FALSE),
    (FALSE);

INSERT INTO order_lines (order_id, product_id, quantity) VALUES
    -- Order 1
    (1, 1, 1),
    (1, 4, 2),
    (1, 6, 1),

    -- Order 2
    (2, 2, 1),
    (2, 5, 1),

    -- Order 3 (cancelled)
    (3, 3, 2),
    (3, 7, 1),

    -- Order 4
    (4, 8, 2),
    (4, 6, 2),

    -- Order 5
    (5, 1, 1),
    (5, 2, 1),
    (5, 4, 1);
