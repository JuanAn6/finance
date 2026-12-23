import SelectField from './SelectField';
import TextField from './TextField';

interface Props {
    errors: Record<string, string>;
    categories: { id: number; name: string }[];
    pattern?: string;
    categoryId?: number;
}

export default function RuleFields({ errors, categories, pattern, categoryId }: Props) {
    return (
        <>
            <TextField
                label="Si el concepto contiene"
                name="pattern"
                defaultValue={pattern}
                error={errors.pattern}
                maxLength={255}
                required
            />
            <p className="-mt-2 text-sm text-slate-600">
                Deja solo lo que se repite, por ejemplo «mercadona». No importan los acentos ni las mayúsculas.
            </p>
            <SelectField
                label="Categoría"
                name="category_id"
                items={[
                    { value: '', label: 'Elige una' },
                    ...categories.map(({ id, name }) => ({ value: String(id), label: name })),
                ]}
                defaultValue={String(categoryId ?? '')}
                error={errors.category_id}
            />
        </>
    );
}
