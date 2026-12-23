import { Form, usePage } from '@inertiajs/react';
import Button from '../../components/Button';
import Checkbox from '../../components/Checkbox';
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
                                <Checkbox name="remember" value="1" />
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
