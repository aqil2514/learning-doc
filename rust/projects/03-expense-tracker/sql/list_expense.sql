SELECT id, amount_cents, category, date, note
FROM expense
WHERE (?1 IS NULL OR category = ?1)
ORDER BY date DESC