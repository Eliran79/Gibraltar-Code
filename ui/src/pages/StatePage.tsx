import { useState } from 'react'
import { useStateEntries, useSetStateValue, useDeleteStateValue, type StateEntry } from '@/api'
import { PageHeader, EmptyState } from '@/components'
import { Card, CardContent, CardHeader, CardTitle, Button, Input, Textarea } from '@/components/ui'
import { Database, Plus, RefreshCw, Trash2, Clock, Edit, X, Check } from 'lucide-react'
import { formatRelativeTime } from '@/lib/utils'

export function StatePage() {
  const [adding, setAdding] = useState(false)

  return (
    <div className="p-6">
      <PageHeader
        title="State"
        description="Shared key-value store"
        actions={
          <Button onClick={() => setAdding(!adding)}>
            <Plus className="mr-2 h-4 w-4" />
            Add Entry
          </Button>
        }
      />

      {adding && <AddStateEntry onClose={() => setAdding(false)} />}
      <StateList />
    </div>
  )
}

function AddStateEntry({ onClose }: { onClose: () => void }) {
  const setStateValue = useSetStateValue()
  const [key, setKey] = useState('')
  const [value, setValue] = useState('')

  const handleAdd = async () => {
    if (!key.trim()) return

    try {
      const parsedValue = JSON.parse(value)
      await setStateValue.mutateAsync({ key: key.trim(), value: parsedValue })
    } catch {
      await setStateValue.mutateAsync({ key: key.trim(), value: value })
    }

    setKey('')
    setValue('')
    onClose()
  }

  return (
    <Card className="mb-6">
      <CardHeader>
        <CardTitle className="text-base">Add State Entry</CardTitle>
      </CardHeader>
      <CardContent className="space-y-4">
        <div>
          <label className="mb-1 block text-sm font-medium">Key</label>
          <Input
            value={key}
            onChange={(e) => setKey(e.target.value)}
            placeholder="Enter key name..."
          />
        </div>
        <div>
          <label className="mb-1 block text-sm font-medium">Value (JSON or text)</label>
          <Textarea
            value={value}
            onChange={(e) => setValue(e.target.value)}
            placeholder='{"example": "value"} or plain text'
            rows={4}
            className="font-mono text-sm"
          />
        </div>
        <div className="flex justify-end gap-2">
          <Button variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button
            onClick={handleAdd}
            disabled={!key.trim() || setStateValue.isPending}
            loading={setStateValue.isPending}
          >
            Add
          </Button>
        </div>
      </CardContent>
    </Card>
  )
}

function StateList() {
  const { data: entries, isLoading, error, refetch, isFetching } = useStateEntries()
  const deleteStateValue = useDeleteStateValue()

  if (isLoading) {
    return (
      <div className="space-y-4">
        {[1, 2, 3].map((i) => (
          <Card key={i} className="animate-pulse">
            <CardContent className="py-4">
              <div className="h-4 w-32 rounded bg-neutral-200 dark:bg-neutral-800" />
              <div className="mt-2 h-4 w-full rounded bg-neutral-200 dark:bg-neutral-800" />
            </CardContent>
          </Card>
        ))}
      </div>
    )
  }

  if (error) {
    return (
      <Card className="border-error">
        <CardContent className="py-4">
          <p className="text-error">Failed to load state: {error.message}</p>
          <Button variant="outline" className="mt-4" onClick={() => refetch()}>
            <RefreshCw className="mr-2 h-4 w-4" />
            Retry
          </Button>
        </CardContent>
      </Card>
    )
  }

  if (!entries || entries.length === 0) {
    return (
      <EmptyState
        icon={Database}
        title="No state entries"
        description="Add your first key-value entry to share state between sessions."
      />
    )
  }

  return (
    <div className="space-y-4">
      <div className="flex justify-end">
        <Button variant="outline" size="sm" onClick={() => refetch()} disabled={isFetching}>
          <RefreshCw className={`mr-2 h-4 w-4 ${isFetching ? 'animate-spin' : ''}`} />
          Refresh
        </Button>
      </div>
      {entries.map((entry) => (
        <StateEntryCard
          key={entry.key}
          entry={entry}
          onDelete={() => deleteStateValue.mutate(entry.key)}
          isDeleting={deleteStateValue.isPending}
        />
      ))}
    </div>
  )
}

interface StateEntryCardProps {
  entry: StateEntry
  onDelete: () => void
  isDeleting: boolean
}

function StateEntryCard({ entry, onDelete, isDeleting }: StateEntryCardProps) {
  const setStateValue = useSetStateValue()
  const [editing, setEditing] = useState(false)
  const [editValue, setEditValue] = useState('')

  const handleEdit = () => {
    setEditValue(typeof entry.value === 'string' ? entry.value : JSON.stringify(entry.value, null, 2))
    setEditing(true)
  }

  const handleSave = async () => {
    try {
      const parsedValue = JSON.parse(editValue)
      await setStateValue.mutateAsync({ key: entry.key, value: parsedValue })
    } catch {
      await setStateValue.mutateAsync({ key: entry.key, value: editValue })
    }
    setEditing(false)
  }

  const formattedValue = typeof entry.value === 'string'
    ? entry.value
    : JSON.stringify(entry.value, null, 2)

  return (
    <Card>
      <CardContent className="py-4">
        <div className="flex items-start justify-between">
          <div className="flex-1">
            <div className="flex items-center gap-2">
              <code className="rounded bg-neutral-100 px-2 py-1 text-sm font-semibold dark:bg-neutral-800">
                {entry.key}
              </code>
              {entry.updated_by && (
                <span className="text-xs text-neutral-500">by {entry.updated_by}</span>
              )}
            </div>
          </div>
          <div className="flex items-center gap-1">
            <span className="flex items-center gap-1 text-xs text-neutral-500">
              <Clock className="h-3 w-3" />
              {formatRelativeTime(entry.updated_at)}
            </span>
            {editing ? (
              <>
                <Button
                  variant="ghost"
                  size="icon"
                  onClick={handleSave}
                  disabled={setStateValue.isPending}
                  className="h-7 w-7 text-success"
                >
                  <Check className="h-3 w-3" />
                </Button>
                <Button
                  variant="ghost"
                  size="icon"
                  onClick={() => setEditing(false)}
                  className="h-7 w-7"
                >
                  <X className="h-3 w-3" />
                </Button>
              </>
            ) : (
              <>
                <Button
                  variant="ghost"
                  size="icon"
                  onClick={handleEdit}
                  className="h-7 w-7 text-neutral-500"
                >
                  <Edit className="h-3 w-3" />
                </Button>
                <Button
                  variant="ghost"
                  size="icon"
                  onClick={onDelete}
                  disabled={isDeleting}
                  className="h-7 w-7 text-neutral-500 hover:text-error"
                >
                  <Trash2 className="h-3 w-3" />
                </Button>
              </>
            )}
          </div>
        </div>
        {editing ? (
          <Textarea
            value={editValue}
            onChange={(e) => setEditValue(e.target.value)}
            className="mt-3 font-mono text-sm"
            rows={5}
          />
        ) : (
          <pre className="mt-3 overflow-x-auto rounded bg-neutral-100 p-3 text-sm dark:bg-neutral-800">
            {formattedValue}
          </pre>
        )}
      </CardContent>
    </Card>
  )
}
