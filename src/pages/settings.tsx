import { useEffect, useState } from 'react';
import {
  Button,
  Input,
  Label,
  Separator,
  Card,
  CardContent,
  CardHeader,
  CardTitle,
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui';
import { Save, RotateCw, Trash2 } from 'lucide-react';
import { settings, backups } from '@/lib/invoke';

export default function SettingsPage() {
  const [s, setS] = useState<any>(null);
  const [, setLoading] = useState(true);
  const [backupsList, setBackupsList] = useState<any[]>([]);
  const [backupLoading, setBackupLoading] = useState(false);

  // Local form state
  const [dailyNew, setDailyNew] = useState('');
  const [dailyReview, setDailyReview] = useState('');
  const [retention, setRetention] = useState('');
  const [retentionError, setRetentionError] = useState<string | null>(null);
  const [backupLocation, setBackupLocation] = useState('');

  useEffect(() => {
    loadAll();
  }, []);

  async function loadAll() {
    const [st, bl] = await Promise.all([
      settings.get(),
      backups.list(),
    ]);
    setS(st);
    setDailyNew(String(st.daily_new_limit));
    setDailyReview(String(st.daily_review_limit));
    setRetention(String(st.desired_retention));
    setBackupLocation(st.backup_location || '');
    setBackupsList(bl);
    setLoading(false);
  }

  async function saveSetting(key: string, value: string) {
    await settings.set(key, value);
    loadAll();
  }

  async function createBackup() {
    setBackupLoading(true);
    try {
      await backups.create('manual', backupLocation || undefined);
      loadAll();
    } finally {
      setBackupLoading(false);
    }
  }

  async function restoreBackup(id: number) {
    if (!window.confirm('Restore from this backup? This will replace your current data.')) return;
    await backups.restore(id);
    window.location.reload();
  }

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-3xl font-bold tracking-tight">Settings</h1>
        <p className="text-muted-foreground">Configure NerDOut.</p>
      </div>

      {/* Study preferences */}
      <Card>
        <CardHeader>
          <CardTitle>Study preferences</CardTitle>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="grid gap-4 md:grid-cols-2">
            <div className="space-y-2">
              <Label>Daily new card limit</Label>
              <Input
                type="number"
                value={dailyNew}
                onChange={(e) => setDailyNew(e.target.value)}
                placeholder="20"
              />
              <Button
                size="sm"
                onClick={() => saveSetting('daily_new_limit', dailyNew || '20')}
              >
                Save
              </Button>
              <p className="text-xs text-muted-foreground">
                Maximum new cards introduced per day.
              </p>
            </div>
            <div className="space-y-2">
              <Label>Daily review limit</Label>
              <Input
                type="number"
                value={dailyReview}
                onChange={(e) => setDailyReview(e.target.value)}
                placeholder="200"
              />
              <Button
                size="sm"
                onClick={() => saveSetting('daily_review_limit', dailyReview || '200')}
              >
                Save
              </Button>
              <p className="text-xs text-muted-foreground">
                Maximum reviews per day.
              </p>
            </div>
          </div>
          <div className="grid gap-4 md:grid-cols-2">
            <div className="space-y-2">
              <Label>Desired retention</Label>
              <Input
                type="number"
                min={50}
                max={99}
                step={1}
                value={retention}
                onChange={(e) => {
                  setRetention(e.target.value);
                  setRetentionError(null);
                }}
                placeholder="90"
              />
              <Button
                size="sm"
                onClick={() => {
                  const pct = Number(retention);
                  if (!Number.isFinite(pct) || pct < 50 || pct > 99) {
                    setRetentionError('Enter a value between 50 and 99 (percent).');
                    return;
                  }
                  setRetentionError(null);
                  saveSetting('desired_retention', String(pct / 100));
                }}
              >
                Save
              </Button>
              {retentionError ? (
                <p className="text-xs text-destructive">{retentionError}</p>
              ) : (
                <p className="text-xs text-muted-foreground">
                  Target probability of remembering a card (percent). 90 is a good default.
                </p>
              )}
            </div>
          </div>
        </CardContent>
      </Card>

      {/* Backup */}
      <Card>
        <CardHeader>
          <CardTitle>Backup</CardTitle>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="space-y-2">
            <Label>Backup location</Label>
            <div className="flex gap-2">
              <Input
                value={backupLocation}
                onChange={(e) => setBackupLocation(e.target.value)}
                placeholder="Choose a folder…"
              />
              <Button size="sm" onClick={() => saveSetting('backup_location', backupLocation)}>
                Save location
              </Button>
            </div>
            <p className="text-xs text-muted-foreground">
              Backups are stored here. Defaults to the app data folder.
            </p>
          </div>

          <Separator />

          <div className="flex items-center justify-between">
            <div>
              <p className="font-medium">Automatic backups</p>
              <p className="text-xs text-muted-foreground">
                A backup is created automatically on app exit.
              </p>
            </div>
            <Button
              size="sm"
              onClick={() =>
                saveSetting('auto_backup_enabled', String(!s?.auto_backup_enabled))
              }
            >
              {s?.auto_backup_enabled ? 'Enabled' : 'Disabled'}
            </Button>
          </div>

          <div className="flex items-center gap-2">
            <Button
              onClick={createBackup}
              disabled={backupLoading}
              className="flex-1"
            >
              {backupLoading ? 'Creating…' : <><Save size={18} /> Create backup now</>}
            </Button>
          </div>

          <div className="space-y-2">
            <Label className="font-medium">Backup history</Label>
            {backupsList.length === 0 ? (
              <p className="text-xs text-muted-foreground text-center py-4">
                No backups yet.
              </p>
            ) : (
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Filename</TableHead>
                    <TableHead className="text-center">Type</TableHead>
                    <TableHead className="text-right">Size</TableHead>
                    <TableHead className="text-right">Created</TableHead>
                    <TableHead className="w-32">Actions</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {backupsList.map((b) => (
                    <TableRow key={b.id}>
                      <TableCell className="max-w-xs truncate">{b.filename}</TableCell>
                      <TableCell className="text-center text-xs">{b.btype}</TableCell>
                      <TableCell className="text-right text-xs">
                        {(b.size_bytes / 1024).toFixed(0)} KB
                      </TableCell>
                      <TableCell className="text-right text-xs">{new Date(b.created_at).toLocaleString()}</TableCell>
                      <TableCell>
                        <div className="flex items-center gap-1">
                          <Button
                            size="sm"
                            variant="outline"
                            onClick={() => restoreBackup(b.id)}
                            className="text-[#0f766e] hover:bg-[#eef2f7]"
                            title="Restore"
                          >
                            <RotateCw size={16} />
                          </Button>
                          <Button
                            size="sm"
                            variant="outline"
                            onClick={() => {
                              if (window.confirm('Delete this backup?')) {
                                // no delete command yet; skip
                              }
                            }}
                            title="Delete"
                            disabled
                          >
                            <Trash2 size={16} />
                          </Button>
                        </div>
                      </TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            )}
          </div>
        </CardContent>
      </Card>

      {/* About */}
      <Card>
        <CardHeader>
          <CardTitle>About NerDOut</CardTitle>
        </CardHeader>
        <CardContent className="space-y-2">
          <p className="text-sm">
            NerDOut is a free, offline-first flashcard application. All data is
            stored locally on your computer.
          </p>
          <p className="text-sm text-muted-foreground">
            Version 0.1.0 &bull; Built with Tauri, React, and SQLite.
          </p>
          <p className="text-sm text-muted-foreground">
            No ads, no subscriptions, no accounts. Forever free.
          </p>
        </CardContent>
      </Card>
    </div>
  );
}
