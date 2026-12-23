import { router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import FormSection, {
    FormField,
    cardClass,
    dangerButtonClass,
    inputClass,
    primaryButtonClass,
    secondaryButtonClass,
    selectClass,
} from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';

type Role = { id: number; name: string; permissions: string[] };
type Account = { id: number; name: string; email: string; role: string; roles: string[] };

function PermissionPicker({
    permissions,
    chosen,
    onToggle,
}: {
    permissions: string[];
    chosen: string[];
    onToggle: (permission: string, checked: boolean) => void;
}) {
    return (
        <div className="grid gap-2 sm:grid-cols-2">
            {permissions.map((permission) => (
                <label
                    key={permission}
                    className="flex cursor-pointer items-center gap-3 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-4 py-3 text-sm"
                >
                    <input
                        type="checkbox"
                        className="h-4 w-4 accent-[var(--color-moss)]"
                        checked={chosen.includes(permission)}
                        onChange={(e) => onToggle(permission, e.target.checked)}
                    />
                    <code className="font-mono text-[13px]">{permission}</code>
                </label>
            ))}
        </div>
    );
}

function RoleCard({ role, permissions }: { role: Role; permissions: string[] }) {
    const [chosen, setChosen] = useState<string[]>(role.permissions);
    const [saving, setSaving] = useState(false);

    function toggle(permission: string, checked: boolean) {
        setChosen(checked ? [...chosen, permission] : chosen.filter((p) => p !== permission));
    }

    function save() {
        setSaving(true);
        router.post(
            `/admin/roles/${encodeURIComponent(role.name)}`,
            { name: role.name, permissions: chosen },
            { preserveScroll: true, onFinish: () => setSaving(false) },
        );
    }

    function destroy() {
        if (!confirm(`Delete role "${role.name}"? Users keep their accounts but lose these permissions.`)) return;
        router.delete(`/admin/roles/${encodeURIComponent(role.name)}`, { preserveScroll: true });
    }

    return (
        <div className="rounded-[2px] border border-[var(--color-line)] p-5">
            <div className="flex flex-wrap items-center gap-3">
                <p className="font-serif text-xl">{role.name}</p>
                {role.name === 'admin' && <StatusBadge tone="moss">built-in, full access</StatusBadge>}
                <span className="text-sm text-[var(--color-muted)]">{chosen.length} permissions</span>
            </div>
            <div className="mt-4">
                <PermissionPicker permissions={permissions} chosen={chosen} onToggle={toggle} />
            </div>
            <div className="mt-4 flex gap-2">
                <button type="button" onClick={save} disabled={saving} className={primaryButtonClass}>
                    {saving ? 'Saving...' : 'Save permissions'}
                </button>
                {role.name !== 'admin' && (
                    <button type="button" onClick={destroy} className={dangerButtonClass}>
                        Delete role
                    </button>
                )}
            </div>
        </div>
    );
}

export default function RolesIndex({
    roles,
    users,
    permissions,
}: {
    roles: Role[];
    users: Account[];
    permissions: string[];
}) {
    const form = useForm({ name: '', permissions: [] as string[] });
    const assign = useForm({ user_id: users[0]?.id ?? 0, role: roles[0]?.name ?? '', revoke: false });

    function toggle(permission: string, checked: boolean) {
        form.setData(
            'permissions',
            checked ? [...form.data.permissions, permission] : form.data.permissions.filter((p) => p !== permission),
        );
    }

    return (
        <AdminLayout title="Roles & permissions" active="roles">
            <div className="grid gap-8">
                <p className="max-w-3xl text-sm leading-6 text-[var(--color-muted)]">
                    Full admins (account role <code className="font-mono">admin</code> or the built-in admin role) pass
                    every check. Staff accounts only reach the sections their roles allow: catalog, orders, customers,
                    marketing, inventory, reports, import/export, roles, audit log, ops and settings.
                </p>

                <section className={`${cardClass} p-6 sm:p-7`}>
                    <h2 className="font-serif text-2xl tracking-tight">Roles</h2>
                    <div className="mt-5 grid gap-5">
                        {roles.map((role) => (
                            <RoleCard key={role.id} role={role} permissions={permissions} />
                        ))}
                    </div>
                </section>

                <form
                    onSubmit={(e) => {
                        e.preventDefault();
                        form.post('/admin/roles', { preserveScroll: true, onSuccess: () => form.reset() });
                    }}
                >
                    <FormSection title="New role" description="Name it after the job, then tick what it may do.">
                        <div className="grid gap-5">
                            <FormField label="Name" required error={form.errors.name}>
                                <input
                                    value={form.data.name}
                                    onChange={(e) => form.setData('name', e.target.value)}
                                    className={inputClass}
                                    placeholder="support"
                                />
                            </FormField>
                            <FormField label="Permissions">
                                <PermissionPicker
                                    permissions={permissions}
                                    chosen={form.data.permissions}
                                    onToggle={toggle}
                                />
                            </FormField>
                            <div>
                                <button type="submit" disabled={form.processing} className={primaryButtonClass}>
                                    {form.processing ? 'Creating...' : 'Create role'}
                                </button>
                            </div>
                        </div>
                    </FormSection>
                </form>

                <section className={`${cardClass} p-6 sm:p-7`}>
                    <h2 className="font-serif text-2xl tracking-tight">Assign roles to users</h2>
                    <form
                        className="mt-5 flex flex-wrap items-end gap-4"
                        onSubmit={(e) => {
                            e.preventDefault();
                            assign.post('/admin/roles/assign', { preserveScroll: true });
                        }}
                    >
                        <label className="grid gap-1 text-sm">
                            <span className="text-[var(--color-muted)]">User</span>
                            <select
                                value={assign.data.user_id}
                                onChange={(e) => assign.setData('user_id', Number(e.target.value))}
                                className={selectClass}
                            >
                                {users.map((user) => (
                                    <option key={user.id} value={user.id}>
                                        {user.name} ({user.email})
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="grid gap-1 text-sm">
                            <span className="text-[var(--color-muted)]">Role</span>
                            <select
                                value={assign.data.role}
                                onChange={(e) => assign.setData('role', e.target.value)}
                                className={selectClass}
                            >
                                {roles.map((role) => (
                                    <option key={role.id} value={role.name}>
                                        {role.name}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="flex cursor-pointer items-center gap-2 pb-2.5 text-sm">
                            <input
                                type="checkbox"
                                className="h-4 w-4 accent-[var(--color-moss)]"
                                checked={assign.data.revoke}
                                onChange={(e) => assign.setData('revoke', e.target.checked)}
                            />
                            Remove instead
                        </label>
                        <button type="submit" disabled={assign.processing} className={secondaryButtonClass}>
                            {assign.data.revoke ? 'Remove role' : 'Assign role'}
                        </button>
                    </form>
                    <div className="mt-6 overflow-hidden rounded-[2px] border border-[var(--color-line)]">
                        <DataGrid
                            id="admin-role-users"
                            rows={users}
                            rowId={(user) => user.id}
                            searchText={(user) => `${user.name} ${user.email} ${user.role} ${user.roles.join(' ')}`}
                            searchPlaceholder="Search users..."
                            pageSize={25}
                            emptyTitle="No users yet"
                            massActions={[
                                {
                                    value: 'export',
                                    label: 'Export selected CSV',
                                    run: (ids) =>
                                        exportSelectionCsv(
                                            'role-users.csv',
                                            users.filter((user) => ids.includes(user.id)),
                                            [
                                                { label: 'ID', value: (user) => user.id },
                                                { label: 'User', value: (user) => user.name },
                                                { label: 'Email', value: (user) => user.email },
                                                { label: 'Account role', value: (user) => user.role },
                                                { label: 'Assigned roles', value: (user) => user.roles.join(', ') },
                                            ],
                                        ),
                                },
                            ]}
                            columns={[
                                {
                                    key: 'user',
                                    label: 'User',
                                    sortValue: (user) => user.name,
                                    render: (user) => (
                                        <>
                                            {user.name} <span className="text-[var(--color-muted)]">{user.email}</span>
                                        </>
                                    ),
                                },
                                {
                                    key: 'account-role',
                                    label: 'Account role',
                                    sortValue: (user) => user.role,
                                    render: (user) => (
                                        <StatusBadge tone={user.role === 'admin' ? 'moss' : 'slate'}>
                                            {user.role}
                                        </StatusBadge>
                                    ),
                                },
                                {
                                    key: 'assigned-roles',
                                    label: 'Assigned roles',
                                    hideOnMobile: true,
                                    sortValue: (user) => user.roles.join(', '),
                                    render: (user) =>
                                        user.roles.length === 0 ? (
                                            <span className="text-[var(--color-muted)]">none</span>
                                        ) : (
                                            user.roles.join(', ')
                                        ),
                                },
                            ]}
                        />
                    </div>
                </section>
            </div>
        </AdminLayout>
    );
}
