import { Field } from '@base-ui/react/field';
import type { ComponentProps } from 'react';

interface Props extends Omit<ComponentProps<typeof Field.Control>, 'className'> {
    label: string;
    error?: string;
}

export default function TextField({ label, error, name, ...props }: Props) {
    return (
        <Field.Root name={name} invalid={Boolean(error)} className="flex flex-col gap-1.5">
            <Field.Label className="text-sm font-medium">{label}</Field.Label>
            <Field.Control
                className={`h-10 rounded-lg border border-slate-300 bg-white text-base focus:border-slate-900 focus:outline-1 focus:outline-slate-900 data-invalid:border-red-700 sm:text-sm ${props.type === 'color' ? 'w-16 p-1' : 'w-full px-3'}`}
                {...props}
            />
            <Field.Error match={Boolean(error)} className="text-sm text-red-700">
                {error}
            </Field.Error>
        </Field.Root>
    );
}
