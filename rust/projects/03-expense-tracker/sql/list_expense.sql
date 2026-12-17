SELECT id, amount_cents, category, date, note
FROM expense
WHERE (?1 IS NULL OR category = ?1)
AND (?2 IS NULL OR substr(date, 1, 7) = ?2)
ORDER BY date DESC