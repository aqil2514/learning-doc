use std::collections::BTreeMap;

use crate::expense::ExpenseDb;

pub fn get_expense_amount_report(data: &[ExpenseDb]) -> i64 {
    data.iter().map(|n| n.amount_cents).sum()
}

pub fn get_expense_amount_report_per_category(data: &[ExpenseDb]) -> BTreeMap<&str, i64> {
    let mut total = BTreeMap::new();

    for expense in data {
        *total.entry(expense.category.to_str()).or_insert(0) += expense.amount_cents
    }

    total
}

pub fn to_rupiah(number: i64) -> String {
    let rupiah = (number / 100).abs();
    let sen = (number % 100).abs();
    let tanda = if number < 0 { "-Rp" } else { "Rp" };
    format!("{tanda} {rupiah},{sen:02}")
}

pub fn print_report(data: &[ExpenseDb]) {
    let strip = "-".repeat(36);
    let total = get_expense_amount_report(data);
    let per_category_report = get_expense_amount_report_per_category(data);

    println!("{}", strip);
    println!("{:<10}|{:>24}|", "Kategori", "Nominal");
    println!("{}", strip);
    for row in per_category_report {
        println!("{:<10}|{:>24}|", row.0, to_rupiah(row.1))
    }
    println!("{}", strip);
    println!("{:<10}|{:>24}|", "Total", to_rupiah(total));
}

pub fn print_list(data: &[ExpenseDb]) {
    let strip = "-".repeat(58);

    println!("{strip}");
    println!(
        "{:<5}|{:<10}|{:<12}|{:<12}|{:>15}",
        "ID", "Tanggal", "Kategori", "Catatan", "Nominal (Rp.)"
    );
    println!("{strip}");
    for row in data {
        let note = row.note.as_deref().unwrap_or("-");
        println!(
            "{:<5}|{:<10}|{:<12}|{:<12}|{:>15}",
            row.id,
            row.date,
            row.category.to_str(),
            note,
            to_rupiah(row.amount_cents)
        )
    }
    println!("{strip}");
    println!("Total Transaksi : {}", data.len());
    println!("{strip}");
}
