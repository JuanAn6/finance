import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

const pages = [{ href: '/', label: 'Resumen' }];

export default function AppLayout({ children }: { children: ReactNode }) {
    const { url, props } = usePage<{ name: string; userName: string }>();
    const path = url.split('?')[0];

    return (
        <div className="min-h-screen bg-white text-slate-900">
            <header className="border-b border-slate-200">
                <div className="mx-auto flex max-w-6xl flex-wrap items-center gap-x-8 gap-y-3 px-4 py-4 sm:px-6">
                    <Link href="/" className="font-semibold tracking-tight">
                        {props.name}
                    </Link>
                    <nav aria-label="Menú" className="order-last flex w-full gap-6 text-sm sm:order-none sm:w-auto">
                        {pages.map(({ href, label }) => (
                            <Link
                                key={href}
                                href={href}
                                aria-current={path === href ? 'page' : undefined}
                                className={path === href ? 'font-medium' : 'text-slate-600 hover:text-slate-900'}
                            >
                                {label}
                            </Link>
                        ))}
                    </nav>
                    <div className="ml-auto flex items-center gap-4 text-sm">
                        <span className="max-w-32 truncate text-slate-600 sm:max-w-none">{props.userName}</span>
                        <Link href="/logout" method="post" as="button" className="hover:underline">
                            Salir
                        </Link>
                    </div>
                </div>
            </header>
            <main className="mx-auto max-w-6xl px-4 py-8 sm:px-6">{children}</main>
        </div>
    );
}
