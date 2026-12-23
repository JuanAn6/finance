import { Checkbox as BaseCheckbox } from '@base-ui/react/checkbox';
import type { ComponentProps } from 'react';

export default function Checkbox(props: Omit<ComponentProps<typeof BaseCheckbox.Root>, 'className'>) {
    return (
        <BaseCheckbox.Root
            className="flex size-5 shrink-0 items-center justify-center rounded border border-slate-300 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-slate-900 data-checked:border-slate-900 data-checked:bg-slate-900"
            {...props}
        >
            <BaseCheckbox.Indicator className="text-white data-unchecked:hidden">
                <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" aria-hidden>
                    <path d="m3 8.5 3.5 3.5L13 5" strokeWidth="2" />
                </svg>
            </BaseCheckbox.Indicator>
        </BaseCheckbox.Root>
    );
}
