import { Checkbox } from '@base-ui/react/checkbox';
import { Form, usePage } from '@inertiajs/react';
import Button from '../../components/Button';
import TextField from '../../components/TextField';

export default function Create() {
    const { name } = usePage<{ name: string }>().props;

    return (
        <main className="flex min-h-screen items-center justify-center bg-white px-4 text-slate-900">
            <div className="w-full max-w-sm">
                <h1 className="text-2xl font-semibold tracking-tight">{name}</h1>

                <Form action="/login" method="post" resetOnError={['password']} className="mt-6 flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <TextField
                                label="Correo electrónico"
                                name="email"
                                type="email"
                                autoComplete="username"
                                error={errors.email}
                                required
                                autoFocus
                            />
                            <TextField
                                label="Contraseña"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                error={errors.password}
                                required
                            />
                            <label className="flex items-center gap-2 text-sm">
                                <Checkbox.Root
                                    name="remember"
                                    value="1"
                                    className="flex size-5 items-center justify-center rounded border border-slate-300 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-slate-900 data-checked:border-slate-900 data-checked:bg-slate-900"
                                >
                                    <Checkbox.Indicator className="text-white data-unchecked:hidden">
                                        <svg
                                            width="14"
                                            height="14"
                                            viewBox="0 0 16 16"
                                            fill="none"
                                            stroke="currentColor"
                                            aria-hidden
                                        >
                                            <path d="m3 8.5 3.5 3.5L13 5" strokeWidth="2" />
                                        </svg>
                                    </Checkbox.Indicator>
                                </Checkbox.Root>
                                Recordarme en este dispositivo
                            </label>
                            <Button type="submit" disabled={processing}>
                                Entrar
                            </Button>
                        </>
                    )}
                </Form>
            </div>
        </main>
    );
}
