use app::support::csv::{self, CsvFormat, DateOrder, DecimalSeparator, Delimiter, Movement, RowError, SavedFormat};

fn read(text: &str) -> (CsvFormat, Vec<Movement>, Vec<RowError>) {
    let format = csv::detect(text, None);
    let (movements, errors) = csv::parse(&csv::rows(text, format.delimiter), &format);

    (format, movements, errors)
}

fn amounts(movements: &[Movement]) -> Vec<String> {
    movements.iter().map(|movement| movement.amount.to_string()).collect()
}

#[test]
fn it_reads_a_spanish_file_with_text_above_the_titles() {
    let (format, movements, errors) = read(
        "Movimientos de la cuenta\nTitular;ANA\n\n\
        Fecha Operación;Fecha Valor;Concepto;Importe;Saldo\n\
        01/12/2026;02/12/2026;COMPRA   MERCADONA;-1.234,56;2.000,00\n\
        03/12/2026;03/12/2026;NOMINA;1.900,5 €;3.900,50\n",
    );

    assert_eq!(format.delimiter, Delimiter::Semicolon);
    assert_eq!(
        (format.date, format.description, format.amount, format.balance),
        (Some(0), Some(2), Some(3), Some(4))
    );
    assert!(errors.is_empty());
    assert_eq!(movements[0].booked_on.to_string(), "2026-12-01");
    assert_eq!(movements[0].description, "COMPRA MERCADONA");
    assert_eq!(amounts(&movements), ["-1234.56", "1900.50"]);
    assert_eq!(movements[1].balance.as_ref().unwrap().to_string(), "3900.50");
}

#[test]
fn it_reads_a_comma_separated_file_with_decimal_dots() {
    let (format, movements, errors) =
        read("Date,Description,Amount\n2026-12-01 10:22:00,\"Bar, Pepe\",-12.50\n2026-12-02,Salary,\"1,900.00\"\n");

    assert_eq!(format.delimiter, Delimiter::Comma);
    assert_eq!(format.date_order, DateOrder::YearMonthDay);
    assert_eq!(format.decimal_separator, DecimalSeparator::Dot);
    assert!(errors.is_empty());
    assert_eq!(movements[0].description, "Bar, Pepe");
    assert_eq!(amounts(&movements), ["-12.50", "1900.00"]);
}

#[test]
fn it_reads_separate_debit_and_credit_columns() {
    let (_, movements, errors) = read(
        "Fecha\tConcepto\tCargo\tAbono\n01/12/26\tLuz\t45,10\t\n02/12/26\tAgua\t-20,00\t\n03/12/26\tNómina\t\t1.900,00\n",
    );

    assert!(errors.is_empty());
    assert_eq!(movements[0].booked_on.to_string(), "2026-12-01");
    assert_eq!(amounts(&movements), ["-45.10", "-20.00", "1900.00"]);
}

#[test]
fn it_understands_different_ways_to_write_a_negative() {
    let (_, movements, errors) = read(
        "Fecha;Concepto;Importe\n01/12/2026;A;10,00-\n01/12/2026;B;(10,00)\n01/12/2026;C;\u{2212}10,00 EUR\n01/12/2026;D;+10,00\n",
    );

    assert!(errors.is_empty());
    assert_eq!(amounts(&movements), ["-10.00", "-10.00", "-10.00", "10.00"]);
}

#[test]
fn it_reports_rows_it_cannot_read_instead_of_guessing() {
    let (_, movements, errors) = read(
        "Fecha;Concepto;Importe\n01/12/2026;Bien;-10,00\n01/12/2026;Bien;-1.000,00\n01/12/2026;Punto;12.50\n31/02/2026;Fecha;1,00\n\
         01/12/2026;;1,00\n01/12/2026;Vacío;\nTotal;;\n",
    );

    assert_eq!(movements.len(), 2);
    assert_eq!(
        errors.iter().map(|error| error.line).collect::<Vec<_>>(),
        [4, 5, 6, 7, 8]
    );
    assert_eq!(errors[0].message, "El importe «12.50» no es válido.");
}

#[test]
fn it_counts_lines_like_a_text_editor() {
    let text = csv::decode(b"Cuenta\r\n\r\n\r\nFecha;Concepto;Importe\r\n;;\r\n01/12/2026;Mal;x\r\n").unwrap();
    let rows = csv::rows(&text, Delimiter::Semicolon);

    assert_eq!(rows.iter().map(|row| row.line).collect::<Vec<_>>(), [1, 4, 6]);
}

#[test]
fn a_stray_quote_never_hides_movements() {
    let (_, movements, errors) =
        read("Fecha;Concepto;Importe\n01/12/2026;Bien;-10,00\n02/12/2026;\"BAR;-5,00\n03/12/2026;Otro;-7,00\n");

    assert_eq!(movements.len(), 1);
    assert_eq!(errors.len(), 1);
}

#[test]
fn identical_movements_on_the_same_day_are_counted() {
    let (_, movements, _) =
        read("Fecha;Concepto;Importe\n01/12/2026;Café;-1,50\n01/12/2026;Café;-1,50\n02/12/2026;Café;-1,50\n");

    assert_eq!(
        movements.iter().map(|movement| movement.occurrence).collect::<Vec<_>>(),
        [1, 2, 1]
    );
}

#[test]
fn it_reuses_the_saved_format_when_the_titles_match() {
    let text = "Aviso\nCuándo;Qué;Cuánto\n01/12/2026;Café;-1,50\n";
    let format = CsvFormat {
        header_row: Some(0),
        date: Some(0),
        description: Some(1),
        amount: Some(2),
        ..csv::detect(text, None)
    };
    let titles = ["Cuándo", "Qué", "Cuánto"].map(str::to_owned).to_vec();
    let saved = SavedFormat { titles, format };

    let reused = csv::detect(text, Some(&saved));
    assert_eq!((reused.header_row, reused.amount), (Some(1), Some(2)));

    let other = csv::detect("Fecha;Concepto;Importe\n01/12/2026;Café;-1,50\n", Some(&saved));
    assert_eq!(other.header_row, Some(0));
    assert_eq!(other.description, Some(1));
}

#[test]
fn it_decodes_windows_files_and_rejects_what_is_not_a_csv() {
    assert_eq!(csv::decode(b"N\xF3mina \x80").unwrap(), "Nómina €");
    assert_eq!(csv::decode("\u{feff}Nómina".as_bytes()).unwrap(), "Nómina");
    assert!(csv::decode(b"PK\x03\x04...").unwrap_err().contains("Excel"));
    assert!(csv::decode(b"<html><table>").unwrap_err().contains("CSV"));
    assert!(csv::decode(b"  \n").is_err());
}
