import { Form } from '@inertiajs/react';
import Button from '../../components/Button';
import DeleteDialog from '../../components/DeleteDialog';
import FormDialog from '../../components/FormDialog';
import RuleFields from '../../components/RuleFields';
import AppLayout from '../../layouts/AppLayout';

interface Category {
    id: number;
    name: string;
    color: string;
}

interface Rule {
    id: number;
    pattern: string;
    category: Category;
}

export default function Index({ rules, categories }: { rules: Rule[]; categories: Category[] }) {
    return (
        <AppLayout>
            <div className="flex items-center justify-between gap-4">
                <h1 className="text-2xl font-semibold tracking-tight">Reglas</h1>
                <FormDialog trigger="Nueva regla" title="Nueva regla" action="/category-rules" method="post">
                    {(errors) => <RuleFields errors={errors} categories={categories} />}
                </FormDialog>
            </div>
            <p className="mt-2 max-w-2xl text-slate-600">
                Ponen la categoría a los movimientos que ya tienes y a los que importes. Si coinciden varias, gana la
                que está más arriba. Nunca cambian una categoría que hayas puesto a mano.
            </p>

            {rules.length === 0 ? (
                <p className="mt-6 text-slate-600">
                    Todavía no hay reglas. También puedes crearlas desde un movimiento.
                </p>
            ) : (
                <ol className="mt-6 divide-y divide-slate-200 rounded-xl border border-slate-200">
                    {rules.map((rule, index) => (
                        <li key={rule.id} className="flex flex-col gap-x-4 py-2 pr-2 pl-4 sm:flex-row sm:items-center">
                            <div className="min-w-0 grow">
                                <p className="font-medium break-words">{rule.pattern}</p>
                                <p className="flex items-center gap-1.5 text-sm text-slate-600">
                                    <span
                                        className="size-2.5 shrink-0 rounded-full"
                                        style={{ backgroundColor: rule.category.color }}
                                    />
                                    <span className="truncate">{rule.category.name}</span>
                                </p>
                            </div>
                            <div className="-ml-4 flex shrink-0 sm:ml-0">
                                {index > 0 && (
                                    <Form
                                        action={`/category-rules/${rule.id}/raise`}
                                        method="post"
                                        options={{ preserveScroll: true }}
                                    >
                                        {({ processing }) => (
                                            <Button
                                                type="submit"
                                                variant="ghost"
                                                aria-label={`Subir ${rule.pattern}`}
                                                disabled={processing}
                                            >
                                                Subir
                                            </Button>
                                        )}
                                    </Form>
                                )}
                                <FormDialog
                                    trigger="Editar"
                                    triggerLabel={`Editar ${rule.pattern}`}
                                    triggerVariant="ghost"
                                    title="Editar regla"
                                    action={`/category-rules/${rule.id}`}
                                    method="put"
                                >
                                    {(errors) => (
                                        <RuleFields
                                            errors={errors}
                                            categories={categories}
                                            pattern={rule.pattern}
                                            categoryId={rule.category.id}
                                        />
                                    )}
                                </FormDialog>
                                <DeleteDialog
                                    name={rule.pattern}
                                    action={`/category-rules/${rule.id}`}
                                    description="Los movimientos que categorizó pasarán a otra regla que coincida o se quedarán sin categoría."
                                />
                            </div>
                        </li>
                    ))}
                </ol>
            )}
        </AppLayout>
    );
}
