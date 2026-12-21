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
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui';
import { Plus, Trash2, Edit2, Play, ArrowLeft, Search } from 'lucide-react';
import { decks, cards as cardApi } from '@/lib/invoke';
import { navigate } from '@/lib/nav';

interface DeckDetailProps {
  deckId: number;
}

export default function DeckDetail({ deckId }: DeckDetailProps) {
  const [deck, setDeck] = useState<any>(null);
  const [cards, setCards] = useState<any[]>([]);
  const [search, setSearch] = useState('');
  const [openCreate, setOpenCreate] = useState(false);
  const [front, setFront] = useState('');
  const [back, setBack] = useState('');

  useEffect(() => {
    load();
  }, [deckId]);

  async function load() {
    const d = await decks.get(deckId);
    setDeck(d || null);
    const c = await cardApi.list(deckId);
    setCards(c);
  }

  const filtered = cards.filter(
    (c) =>
      c.front.toLowerCase().includes(search.toLowerCase()) ||
      c.back.toLowerCase().includes(search.toLowerCase()),
  );

  async function createCard() {
    if (!front.trim()) return;
    await cardApi.create({ deck_id: deckId, front: front.trim(), back: back.trim() });
    setFront('');
    setBack('');
    setOpenCreate(false);
    load();
  }

  async function deleteCard(id: number) {
    if (!window.confirm('Delete this card?')) return;
    await cardApi.delete(id);
    load();
  }

  async function startStudy() {
    if (!deck) return;
    navigate(`/study?deck=${deckId}`);
  }

  return (
    <div className="space-y-6">
      <div className="flex flex-col lg:flex-row lg:items-center lg:justify-between gap-4">
        <div className="flex items-center gap-3">
          <button
            onClick={() => navigate('/decks')}
            className="text-sm text-muted-foreground hover:text-primary flex items-center gap-1"
          >
            <ArrowLeft className="h-4 w-4" /> Decks
          </button>
        </div>
        <div>
          <h1 className="text-3xl font-bold tracking-tight">
            {deck ? deck.name : 'Deck'}
          </h1>
          <p className="text-muted-foreground">
            {deck ? `${deck.card_count ?? 0} cards · ${deck.due_count ?? 0} due` : ''}
          </p>
        </div>
        <div className="flex items-center gap-2 ml-auto">
          <Button onClick={startStudy} className="px-6">
            <Play className="mr-2 h-4 w-4" /> Study deck
          </Button>
          <Button variant="outline" onClick={() => setOpenCreate(true)}>
            <Plus className="mr-2 h-4 w-4" /> Add card
          </Button>
        </div>
      </div>

      <div className="flex items-center gap-2">
        <div className="relative">
          <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-muted-foreground" />
          <Input
            placeholder="Search cards…"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            className="w-72 pl-9"
          />
        </div>
      </div>

      <div className="rounded-xl border border-input bg-card overflow-hidden">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead className="w-1/3">Front</TableHead>
              <TableHead className="w-1/3">Back</TableHead>
              <TableHead className="text-center w-20">State</TableHead>
              <TableHead className="w-24">Actions</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {filtered.length === 0 ? (
              <TableRow>
                <TableCell colSpan={4} className="text-center py-8 text-muted-foreground">
                  No cards in this deck yet.
                </TableCell>
              </TableRow>
            ) : (
              filtered.map((c) => (
                <TableRow key={c.id}>
                  <TableCell className="max-w-xs truncate">{c.front}</TableCell>
                  <TableCell className="max-w-xs truncate">{c.back}</TableCell>
                  <TableCell className="text-center">
                    <Badge variant="outline">
                      {c.state === 0 ? 'New' : c.state === 1 ? 'Learning' : 'Review'}
                    </Badge>
                  </TableCell>
                  <TableCell>
                    <div className="flex items-center gap-2">
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          setFront(c.front);
                          setBack(c.back);
                          setOpenCreate(true);
                        }}
                        className="text-muted-foreground hover:text-[#0f7666]"
                        title="Edit"
                      >
                        <Edit2 className="h-4 w-4" />
                      </button>
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          deleteCard(c.id);
                        }}
                        className="text-muted-foreground hover:text-red-600"
                        title="Delete"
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

      {/* Add/edit card dialog */}
      <Dialog open={openCreate} onOpenChange={setOpenCreate}>
<DialogContent>
          <DialogHeader>
            <DialogTitle>{deck ? 'Edit card' : 'Add card'}</DialogTitle>
            <DialogDescription>
              Enter the front and back of the flashcard.
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-4 p-4">
            <div className="space-y-2">
              <Label>Front</Label>
              <Input
                value={front}
                onChange={(e) => setFront(e.target.value)}
                placeholder="Question / prompt"
              />
            </div>
            <div className="space-y-2">
              <Label>Back</Label>
              <Input
                value={back}
                onChange={(e) => setBack(e.target.value)}
                placeholder="Answer"
              />
            </div>
          </div>
          <DialogFooter>
            <Button variant="outline" onClick={() => setOpenCreate(false)}>
              Cancel
            </Button>
            <Button onClick={createCard}>Save card</Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}
