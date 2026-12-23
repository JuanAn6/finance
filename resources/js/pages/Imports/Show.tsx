import { Form, router } from '@inertiajs/react';
import { useState } from 'react';
import Button from '../../components/Button';
import Checkbox from '../../components/Checkbox';
import DeleteDialog from '../../components/DeleteDialog';
import SelectField from '../../components/SelectField';
import { formatDate, formatMoney } from '../../format';
import AppLayout from '../../layouts/AppLayout';

type Column = 'date' | 'description' | 'amount' | 'debit' | 'credit' | 'balance';

type Format = Record<Column | 'header_row', number | null> & {
    delimiter: string;
    date_order: string;
    decimal_separator: string;
};

interface Suspect {
    position: number;
    booked_on: string;
    description: string;
    amount: string;
    saved_on: string;
    saved_description: string;
}

interface Props {
    import: { id: number; filename: string; format: Format };
    accountName: string;
    columns: number;
    rows: { line: number; cells: string[] }[];
    missing: string | null;
    newCount: number;
    duplicateCount: number;
    suspects: Suspect[];
    repeated: { filename: string; completed_at: string; account: { name: string } } | null;
    errorCount: number;
    rowErrors: { line: number; message: string }[];
    movements: { booked_on: string; description: string; amount: string; occurrence: number }[];
    from: string | null;
    to: string | null;
}

const NONE = 'none';

const delimiters = [
    { value: 'semicolon', label: 'Punto y coma (;)' },
    { value: 'comma', label: 'Coma (,)' },
    { value: 'tab', label: 'Tabulador' },
];

const dateOrders = [
    { value: 'day_month_year', label: 'Día/mes/año' },
    { value: 'year_month_day', label: 'Año-mes-día' },
    { value: 'month_day_year', label: 'Mes/día/año' },
];

const decimalSeparators = [
    { value: 'comma', label: 'Coma (1.234,56)' },
    { value: 'dot', label: 'Punto (1,234.56)' },
];

export default function Show({ import: item, accountName, columns, rows, suspects, repeated, ...preview }: Props) {
    const [format, setFormat] = useState(item.format);
    const [updating, setUpdating] = useState(false);
    const [accepted, setAccepted] = useState<number[]>([]);
    const url = `/imports/${item.id}`;

    function change(changes: Partial<Format>) {
        const next = { ...format, ...changes };

        setFormat(next);
        setAccepted([]);
        router.put(url, next, {
            preserveScroll: true,
            onStart: () => setUpdating(true),
            onFinish: () => setUpdating(false),
        });
    }

    const titles = format.header_row === null ? [] : (rows[format.header_row]?.cells ?? []);
    const columnItems = Array.from({ length: columns }, (_, index) => ({
        value: String(index),
        label: titles[index] || `Columna ${index + 1}${rows[0]?.cells[index] ? ` (${rows[0].cells[index]})` : ''}`,
    }));
    const rowItems = rows.map((row, index) => ({
        value: String(index),
        label: `Línea ${row.line}: ${row.cells.filter(Boolean).join(', ')}`,
    }));

    const total = preview.newCount + accepted.length;

    function numberField(field: Column | 'header_row', label: string, none: string, items = columnItems) {
        return (
            <SelectField
                label={label}
                name={field}
                items={[{ value: NONE, label: none }, ...items]}
                value={format[field] === null ? NONE : String(format[field])}
                onChange={(value) => change({ [field]: value === NONE ? null : Number(value) })}
            />
        );
    }

    return (
        <AppLayout>
            <h1 className="text-2xl font-semibold tracking-tight">Revisar importación</h1>
            <p className="mt-1 break-words text-slate-600">
                {item.filename} · {accountName}
            </p>

            {repeated && (
                <p role="status" className="mt-6 rounded-lg bg-amber-50 px-4 py-3 text-sm break-words text-amber-900">
                    <strong className="font-medium">Ya importaste este documento</strong> el{' '}
                    {formatDate(repeated.completed_at)} en «{repeated.account.name}», con el nombre {repeated.filename}.
                </p>
            )}

            <section className="mt-8">
                <h2 className="font-semibold">Columnas del fichero</h2>
                <div className="mt-3 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    {numberField('date', 'Fecha', 'Sin elegir')}
                    {numberField('description', 'Concepto', 'Sin elegir')}
                    {numberField('amount', 'Importe', 'En dos columnas')}
                    {format.amount === null && numberField('debit', 'Cargos', 'Sin elegir')}
                    {format.amount === null && numberField('credit', 'Abonos', 'Sin elegir')}
                    {numberField('balance', 'Saldo (opcional)', 'No está')}
                </div>
            </section>

            <section className="mt-8">
                <h2 className="font-semibold">Formato</h2>
                <div className="mt-3 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <SelectField
                        label="Separador"
                        name="delimiter"
                        items={delimiters}
                        value={format.delimiter}
                        onChange={(delimiter) => change({ delimiter })}
                    />
                    {numberField('header_row', 'Títulos de las columnas', 'No tiene', rowItems)}
                    <SelectField
                        label="Fechas"
                        name="date_order"
                        items={dateOrders}
                        value={format.date_order}
                        onChange={(date_order) => change({ date_order })}
                    />
                    <SelectField
                        label="Decimales"
                        name="decimal_separator"
                        items={decimalSeparators}
                        value={format.decimal_separator}
                        onChange={(decimal_separator) => change({ decimal_separator })}
                    />
                </div>
            </section>

            <Preview {...preview} suspectCount={suspects.length} />

            {suspects.length > 0 && <Suspects suspects={suspects} accepted={accepted} onChange={setAccepted} />}

            <div className="mt-8 flex items-center gap-3">
                {total > 0 && (
                    <Form action={`${url}/complete`} method="post" transform={() => ({ accepted })}>
                        {({ processing }) => (
                            <Button type="submit" disabled={processing || updating}>
                                {total === 1 ? 'Importar 1 movimiento' : `Importar ${total} movimientos`}
                            </Button>
                        )}
                    </Form>
                )}
                <DeleteDialog
                    label="Descartar"
                    name={item.filename}
                    action={url}
                    description="No se ha importado ningún movimiento de este fichero."
                />
            </div>
        </AppLayout>
    );
}

type PreviewProps = Omit<Props, 'import' | 'accountName' | 'columns' | 'rows' | 'suspects' | 'repeated'> & {
    suspectCount: number;
};

function Preview({
    missing,
    newCount,
    duplicateCount,
    suspectCount,
    errorCount,
    rowErrors,
    movements,
    from,
    to,
}: PreviewProps) {
    if (missing) {
        return (
            <p role="status" className="mt-8 rounded-lg bg-amber-50 px-4 py-3 text-sm text-amber-900">
                {missing}
            </p>
        );
    }

    return (
        <section className="mt-8">
            <h2 className="font-semibold">Vista previa</h2>
            <p role="status" className="mt-1 text-sm text-slate-600">
                {newCount === 1 ? '1 movimiento nuevo' : `${newCount} movimientos nuevos`}
                {from && to && `, del ${formatDate(from)} al ${formatDate(to)}`}
                {duplicateCount > 0 && ` · ${duplicateCount} ya ${duplicateCount === 1 ? 'importado' : 'importados'}`}
                {suspectCount > 0 &&
                    ` · ${suspectCount} ${suspectCount === 1 ? 'posible duplicado' : 'posibles duplicados'}`}
                {errorCount > 0 && ` · ${errorCount} con errores`}
            </p>

            {errorCount > 0 && (
                <div className="mt-4 rounded-lg bg-amber-50 px-4 py-3 text-sm text-amber-900">
                    <p className="font-medium">Estas líneas no se importarán:</p>
                    <ul className="mt-1">
                        {rowErrors.map(({ line, message }) => (
                            <li key={line} className="break-words">
                                Línea {line}: {message}
                            </li>
                        ))}
                    </ul>
                    {errorCount > rowErrors.length && <p>Y {errorCount - rowErrors.length} más.</p>}
                </div>
            )}

            {movements.length > 0 && (
                <ul className="mt-4 divide-y divide-slate-200 rounded-xl border border-slate-200 text-sm">
                    {movements.map((movement) => (
                        <li
                            key={`${movement.booked_on}|${movement.amount}|${movement.description}|${movement.occurrence}`}
                            className="flex items-baseline gap-4 px-4 py-3"
                        >
                            <span className="text-slate-600 tabular-nums">{formatDate(movement.booked_on)}</span>
                            <span className="min-w-0 grow break-words">{movement.description}</span>
                            <span className="font-medium whitespace-nowrap tabular-nums">
                                {formatMoney(movement.amount)}
                            </span>
                        </li>
                    ))}
                </ul>
            )}
            {newCount > movements.length && (
                <p className="mt-2 text-sm text-slate-600">Y {newCount - movements.length} más.</p>
            )}
        </section>
    );
}

interface SuspectsProps {
    suspects: Suspect[];
    accepted: number[];
    onChange: (accepted: number[]) => void;
}

function Suspects({ suspects, accepted, onChange }: SuspectsProps) {
    return (
        <section className="mt-8">
            <h2 className="font-semibold">Posibles duplicados</h2>
            <p className="mt-1 max-w-2xl text-sm text-slate-600">
                Coinciden en fecha e importe con otro que ya tienes, o en concepto e importe con pocos días de
                diferencia. No se importarán, salvo los que marques.
            </p>
            <ul className="mt-4 divide-y divide-slate-200 rounded-xl border border-slate-200 text-sm">
                {suspects.map(({ position, ...suspect }) => (
                    <li key={position}>
                        <label className="flex items-center gap-4 px-4 py-3">
                            <Checkbox
                                checked={accepted.includes(position)}
                                onCheckedChange={(checked) =>
                                    onChange(
                                        checked
                                            ? [...accepted, position]
                                            : accepted.filter((item) => item !== position),
                                    )
                                }
                            />
                            <span className="min-w-0 grow">
                                <span className="block break-words">
                                    <span className="text-slate-600 tabular-nums">{formatDate(suspect.booked_on)}</span>{' '}
                                    {suspect.description}
                                </span>
                                <span className="block break-words text-slate-600">
                                    Ya tienes: {formatDate(suspect.saved_on)} {suspect.saved_description}
                                </span>
                            </span>
                            <span className="font-medium whitespace-nowrap tabular-nums">
                                {formatMoney(suspect.amount)}
                            </span>
                        </label>
                    </li>
                ))}
            </ul>
        </section>
    );
}
