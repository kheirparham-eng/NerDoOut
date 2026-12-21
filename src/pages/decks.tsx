import { useEffect, useState } from 'react';
import {
  Button,
  Input,
  Label,
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
  Badge,
} from '@/components/ui';
import { Search, Trash2, Edit2, ArrowRight } from 'lucide-react';
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { decks } from '@/lib/invoke';
import { navigate } from '@/lib/nav';
import { cn } from '@/lib/utils';

export default function DecksPage() {
  const [decksList, setDecksList] = useState<any[]>([]);
  const [search, setSearch] = useState('');
  const [sort, setSort] = useState<'name' | 'due' | 'cards'>('name');
  const [openCreate, setOpenCreate] = useState(false);
  const [deckName, setDeckName] = useState('');
  const [deckDesc, setDeckDesc] = useState('');

  useEffect(() => {
    load();
  }, []);

  async function load() {
    const list = await decks.list();
    setDecksList(list);
  }

  const filtered = decksList
    .filter((d) => d.name.toLowerCase().includes(search.toLowerCase()))
    .sort((a, b) => {
      if (sort === 'name') return a.name.localeCompare(b.name);
      if (sort === 'due') return (b.due_count ?? 0) - (a.due_count ?? 0);
      return (b.card_count ?? 0) - (a.card_count ?? 0);
    });

  async function createDeck() {
    if (!deckName.trim()) return;
    await decks.create({ name: deckName.trim(), description: deckDesc.trim() || undefined });
    setDeckName('');
    setDeckDesc('');
    setOpenCreate(false);
    load();
  }

  async function deleteDeck(id: number) {
    if (!window.confirm('Delete this deck and all its cards?')) return;
    await decks.delete(id);
    load();
  }

  return (
    <div className="space-y-6">
      <div className="flex flex-col lg:flex-row lg:items-center lg:justify-between gap-4">
        <div>
          <h1 className="text-3xl font-bold tracking-tight">Decks</h1>
          <p className="text-muted-foreground">Organize your cards into decks.</p>
        </div>
        <div className="flex items-center gap-2">
          <div className="relative">
            <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-muted-foreground" />
            <Input
              placeholder="Search decks…"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              className="w-64 pl-9"
            />
          </div>
          <Button onClick={() => setOpenCreate(true)}>New deck</Button>
        </div>
      </div>

      <div className="flex flex-col lg:flex-row gap-4">
        {/* Sort controls */}
        <div className="flex items-center gap-2 text-xs text-muted-foreground">
          <span>Sort by:</span>
          {['name', 'due', 'cards'].map((s) => (
            <button
              key={s}
              onClick={() => setSort(s as any)}
              className={cn(
                'px-2 py-1 rounded hover:bg-muted',
                sort === s
                  ? 'bg-[#0f766e] text-white'
                  : 'text-[#475569]',
              )}
            >
              {s === 'name' ? 'Name' : s === 'due' ? 'Due count' : 'Card count'}
            </button>
          ))}
        </div>
      </div>

      <div className="rounded-xl border border-input bg-card">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead className="w-48">Name</TableHead>
              <TableHead className="text-center">Cards</TableHead>
              <TableHead className="text-center">Due</TableHead>
              <TableHead className="text-center">New</TableHead>
              <TableHead className="text-center">Learning</TableHead>
              <TableHead className="w-24">Actions</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {filtered.length === 0 ? (
              <TableRow>
                <TableCell colSpan={6} className="text-center py-8 text-muted-foreground">
                  No decks found. Create your first deck to get started.
                </TableCell>
              </TableRow>
            ) : (
              filtered.map((d) => (
                <TableRow key={d.id} onClick={() => (navigate(`/decks/${d.id}`))}>
                  <TableCell className="font-medium">{d.name}</TableCell>
                  <TableCell className="text-center">{d.card_count ?? 0}</TableCell>
                  <TableCell className="text-center">
                    <Badge variant={ (d.due_count ?? 0) > 0 ? 'destructive' : 'secondary' }>
                      {d.due_count ?? 0}
                    </Badge>
                  </TableCell>
                  <TableCell className="text-center">{d.new_count ?? 0}</TableCell>
                  <TableCell className="text-center">{d.learning_count ?? 0}</TableCell>
                  <TableCell>
                    <div className="flex items-center gap-2">
                      <button
                        onClick={(e) => { e.stopPropagation(); navigate(`/decks/${d.id}`); }}
                        className="text-muted-foreground hover:text-primary"
                        title="Open deck"
                      >
                        <ArrowRight className="h-4 w-4" />
                      </button>
                      <button
                        onClick={(e) => { e.stopPropagation(); setOpenCreate(true); }}
                        className="text-muted-foreground hover:text-[#0f7666]"
                        title="Edit"
                      >
                        <Edit2 className="h-4 w-4" />
                      </button>
                      <button
                        onClick={(e) => { e.stopPropagation(); deleteDeck(d.id); }}
                        className="text-muted-foreground hover:text-red-600"
                        title="Delete deck"
                      >
                        <Trash2 className="h-4 w-4" />
                      </button>
                    </div>
                  </TableCell>
                </TableRow>
              ))
            )}
          </TableBody>
        </Table>
      </div>

      {/* Create deck dialog */}
      <Dialog open={openCreate} onOpenChange={setOpenCreate}>
<DialogContent>
          <DialogHeader>
            <DialogTitle>Create deck</DialogTitle>
            <DialogDescription>
              Give your new deck a name and optional description.
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-4 p-4">
            <div className="grid gap-4">
              <div className="space-y-2">
                <Label>Deck name</Label>
                <Input
                  value={deckName}
                  onChange={(e) => setDeckName(e.target.value)}
                  placeholder="e.g. Spanish vocabulary"
                />
              </div>
              <div className="space-y-2">
                <Label>Description</Label>
                <Input
                  value={deckDesc}
                  onChange={(e) => setDeckDesc(e.target.value)}
                  placeholder="Optional description"
                />
              </div>
            </div>
          </div>
          <DialogFooter>
            <Button variant="outline" onClick={() => setOpenCreate(false)}>
              Cancel
            </Button>
            <Button onClick={createDeck}>Create deck</Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}
