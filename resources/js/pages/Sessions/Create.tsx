import { Form, usePage } from '@inertiajs/react';

const input =
    'mt-1 h-10 w-full rounded border border-slate-300 bg-white px-3 text-sm focus:outline-2 focus:outline-offset-1 focus:outline-slate-900';

export default function Create() {
    const { name } = usePage<{ name: string }>().props;

    return (
        <main className="flex min-h-screen items-center justify-center bg-white px-4 text-slate-900">
            <div className="w-full max-w-sm">
                <h1 className="text-2xl font-semibold tracking-tight">{name}</h1>

                <Form action="/login" method="post" resetOnError={['password']} className="mt-6 space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <label className="block text-sm">
                                Correo electrónico
                                <input
                                    type="email"
                                    name="email"
                                    autoComplete="username"
                                    required
                                    autoFocus
                                    className={input}
                                />
                            </label>
                            <label className="block text-sm">
                                Contraseña
                                <input
                                    type="password"
                                    name="password"
                                    autoComplete="current-password"
                                    required
                                    className={input}
                                />
                            </label>
                            {(errors.email || errors.password) && (
                                <p role="alert" className="text-sm text-red-700">
                                    {errors.email ?? errors.password}
                                </p>
                            )}
                            <label className="flex items-center gap-2 text-sm">
                                <input type="checkbox" name="remember" value="1" className="size-4 accent-slate-900" />
                                Recordarme en este dispositivo
                            </label>
                            <button
                                type="submit"
                                disabled={processing}
                                className="h-10 w-full rounded bg-slate-900 px-4 text-sm text-white hover:bg-slate-700 disabled:opacity-60"
                            >
                                Entrar
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </main>
    );
}
