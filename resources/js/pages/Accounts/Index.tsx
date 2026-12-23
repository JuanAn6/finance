import DeleteDialog from '../../components/DeleteDialog';
import FormDialog from '../../components/FormDialog';
import TextField from '../../components/TextField';
import AppLayout from '../../layouts/AppLayout';

interface Account {
    id: number;
    name: string;
    bank: string | null;
}

export default function Index({ accounts }: { accounts: Account[] }) {
    return (
        <AppLayout>
            <div className="flex items-center justify-between gap-4">
                <h1 className="text-2xl font-semibold tracking-tight">Cuentas</h1>
                <FormDialog trigger="Nueva cuenta" title="Nueva cuenta" action="/accounts" method="post">
                    {(errors) => <Fields errors={errors} />}
                </FormDialog>
            </div>

            {accounts.length === 0 ? (
                <p className="mt-6 text-slate-600">Crea una cuenta para poder importar sus movimientos.</p>
            ) : (
                <ul className="mt-6 divide-y divide-slate-200 rounded-xl border border-slate-200">
                    {accounts.map((account) => (
                        <li key={account.id} className="flex items-center gap-1 py-3 pr-2 pl-4">
                            <div className="min-w-0 grow">
                                <p className="truncate font-medium">{account.name}</p>
                                {account.bank && <p className="truncate text-sm text-slate-600">{account.bank}</p>}
                            </div>
                            <FormDialog
                                trigger="Editar"
                                triggerLabel={`Editar ${account.name}`}
                                triggerVariant="ghost"
                                title="Editar cuenta"
                                action={`/accounts/${account.id}`}
                                method="put"
                            >
                                {(errors) => <Fields errors={errors} account={account} />}
                            </FormDialog>
                            <DeleteDialog
                                name={account.name}
                                action={`/accounts/${account.id}`}
                                description="Se borrarán también sus movimientos. No se puede deshacer."
                            />
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}

function Fields({ errors, account }: { errors: Record<string, string>; account?: Account }) {
    return (
        <>
            <TextField
                label="Nombre"
                name="name"
                defaultValue={account?.name}
                error={errors.name}
                maxLength={100}
                required
            />
            <TextField
                label="Banco (opcional)"
                name="bank"
                defaultValue={account?.bank ?? ''}
                error={errors.bank}
                maxLength={100}
            />
        </>
    );
}
