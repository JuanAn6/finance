import { Button as BaseButton } from '@base-ui/react/button';
import type { ComponentProps } from 'react';

const variants = {
    primary: 'bg-slate-900 text-white hover:bg-slate-700',
    secondary: 'border border-slate-300 bg-white hover:bg-slate-50',
    danger: 'bg-red-700 text-white hover:bg-red-800',
    ghost: 'text-slate-600 hover:bg-slate-100 hover:text-slate-900',
};

export function buttonClass(variant: keyof typeof variants = 'primary') {
    return `inline-flex h-10 items-center justify-center rounded-lg px-4 text-sm font-medium select-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-slate-900 data-disabled:opacity-60 ${variants[variant]}`;
}

interface Props extends Omit<ComponentProps<typeof BaseButton>, 'className'> {
    variant?: keyof typeof variants;
    className?: string;
}

export default function Button({ variant, className = '', ...props }: Props) {
    return <BaseButton className={`${buttonClass(variant)} ${className}`} {...props} />;
}
