import { Menu } from '@base-ui/react/menu';
import { Link, router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

const pages = [
    { href: '/', label: 'Resumen' },
    { href: '/transactions', label: 'Movimientos' },
    { href: '/accounts', label: 'Cuentas' },
    { href: '/categories', label: 'Categorías' },
    { href: '/category-rules', label: 'Reglas' },
    { href: '/imports', label: 'Importar' },
];

export default function AppLayout({ children }: { children: ReactNode }) {
    const { url, props, flash } = usePage<{ name: string; userName: string }>();
    const path = url.split('?')[0];

    return (
        <div className="min-h-screen bg-white text-slate-900">
            <header className="border-b border-slate-200">
                <div className="mx-auto flex max-w-6xl flex-wrap items-center gap-x-8 gap-y-3 px-4 py-3 sm:px-6">
                    <Link href="/" className="font-semibold tracking-tight">
                        {props.name}
                    </Link>
                    <nav
                        aria-label="Menú"
                        className="order-last grid w-full grid-cols-3 gap-x-6 text-sm sm:flex lg:order-none lg:w-auto"
                    >
                        {pages.map(({ href, label }) => (
                            <Link
                                key={href}
                                href={href}
                                aria-current={path === href ? 'page' : undefined}
                                className={`py-2 sm:py-0 ${path === href ? 'font-medium' : 'text-slate-600 hover:text-slate-900'}`}
                            >
                                {label}
                            </Link>
                        ))}
                    </nav>
                    <Menu.Root>
                        <Menu.Trigger className="ml-auto flex h-10 max-w-40 items-center gap-1.5 rounded-lg px-3 text-sm select-none hover:bg-slate-100 focus-visible:outline-2 focus-visible:outline-slate-900 data-popup-open:bg-slate-100">
                            <span className="truncate">{props.userName}</span>
                            <svg
                                width="16"
                                height="16"
                                viewBox="0 0 16 16"
                                fill="none"
                                stroke="currentColor"
                                className="shrink-0 text-slate-500"
                                aria-hidden
                            >
                                <path d="m4 6 4 4 4-4" strokeWidth="1.5" />
                            </svg>
                        </Menu.Trigger>
                        <Menu.Portal>
                            <Menu.Positioner className="z-10" sideOffset={4} align="end">
                                <Menu.Popup className="min-w-36 rounded-lg border border-slate-200 bg-white p-1 text-slate-900 shadow-lg outline-none">
                                    <Menu.Item
                                        onClick={() => router.post('/logout')}
                                        className="flex h-9 cursor-default items-center rounded-md px-2 text-sm outline-none select-none data-highlighted:bg-slate-100"
                                    >
                                        Salir
                                    </Menu.Item>
                                </Menu.Popup>
                            </Menu.Positioner>
                        </Menu.Portal>
                    </Menu.Root>
                </div>
            </header>
            <main className="mx-auto max-w-6xl px-4 py-8 sm:px-6">
                {typeof flash.toast === 'string' && (
                    <p role="status" className="mb-6 rounded-lg bg-emerald-50 px-4 py-3 text-sm text-emerald-900">
                        {flash.toast}
                    </p>
                )}
                {children}
            </main>
        </div>
    );
}
