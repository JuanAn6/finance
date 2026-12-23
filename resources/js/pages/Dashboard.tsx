import AppLayout from '../layouts/AppLayout';

export default function Dashboard() {
    return (
        <AppLayout>
            <h1 className="text-2xl font-semibold tracking-tight">Resumen</h1>
            <p className="mt-3 text-slate-600">Todavía no hay movimientos.</p>
        </AppLayout>
    );
}
