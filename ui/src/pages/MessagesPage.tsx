import { useState } from 'react'
import { useMessages, useSendMessage, useDeleteMessage, useSessions, type Message } from '@/api'
import { PageHeader, EmptyState } from '@/components'
import { Card, CardContent, CardHeader, CardTitle, Badge, Button, Textarea, Select } from '@/components/ui'
import { MessageSquare, RefreshCw, Trash2, Send, Clock, ArrowRight } from 'lucide-react'
import { formatRelativeTime } from '@/lib/utils'

const priorityColors: Record<string, 'default' | 'secondary' | 'warning' | 'error'> = {
  low: 'secondary',
  normal: 'default',
  high: 'warning',
  urgent: 'error',
}

export function MessagesPage() {
  const [composing, setComposing] = useState(false)

  return (
    <div className="p-6">
      <PageHeader
        title="Messages"
        description="Inter-session communication"
        actions={
          <Button onClick={() => setComposing(!composing)}>
            <Send className="mr-2 h-4 w-4" />
            Compose
          </Button>
        }
      />

      {composing && <ComposeMessage onClose={() => setComposing(false)} />}
      <MessageList />
    </div>
  )
}

function ComposeMessage({ onClose }: { onClose: () => void }) {
  const { data: sessions } = useSessions()
  const sendMessage = useSendMessage()
  const [to, setTo] = useState('')
  const [content, setContent] = useState('')
  const [priority, setPriority] = useState<'low' | 'normal' | 'high' | 'urgent'>('normal')

  const handleSend = async () => {
    if (!to || !content.trim()) return

    await sendMessage.mutateAsync({
      to,
      content: content.trim(),
      priority,
    })

    setTo('')
    setContent('')
    setPriority('normal')
    onClose()
  }

  return (
    <Card className="mb-6">
      <CardHeader>
        <CardTitle className="text-base">Compose Message</CardTitle>
      </CardHeader>
      <CardContent className="space-y-4">
        <div className="grid gap-4 md:grid-cols-2">
          <div>
            <label className="mb-1 block text-sm font-medium">To</label>
            <Select value={to} onChange={(e) => setTo(e.target.value)}>
              <option value="">Select session...</option>
              {sessions?.map((s) => (
                <option key={s.id} value={s.name}>
                  {s.name}
                </option>
              ))}
            </Select>
          </div>
          <div>
            <label className="mb-1 block text-sm font-medium">Priority</label>
            <Select
              value={priority}
              onChange={(e) => setPriority(e.target.value as typeof priority)}
            >
              <option value="low">Low</option>
              <option value="normal">Normal</option>
              <option value="high">High</option>
              <option value="urgent">Urgent</option>
            </Select>
          </div>
        </div>
        <div>
          <label className="mb-1 block text-sm font-medium">Message</label>
          <Textarea
            value={content}
            onChange={(e) => setContent(e.target.value)}
            placeholder="Enter your message..."
            rows={4}
          />
        </div>
        <div className="flex justify-end gap-2">
          <Button variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button
            onClick={handleSend}
            disabled={!to || !content.trim() || sendMessage.isPending}
            loading={sendMessage.isPending}
          >
            <Send className="mr-2 h-4 w-4" />
            Send
          </Button>
        </div>
      </CardContent>
    </Card>
  )
}

function MessageList() {
  const { data: messages, isLoading, error, refetch, isFetching } = useMessages()
  const deleteMessage = useDeleteMessage()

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
          <p className="text-error">Failed to load messages: {error.message}</p>
          <Button variant="outline" className="mt-4" onClick={() => refetch()}>
            <RefreshCw className="mr-2 h-4 w-4" />
            Retry
          </Button>
        </CardContent>
      </Card>
    )
  }

  if (!messages || messages.length === 0) {
    return (
      <EmptyState
        icon={MessageSquare}
        title="No messages"
        description="No messages have been sent between sessions yet."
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
      {messages.map((message) => (
        <MessageCard
          key={message.id}
          message={message}
          onDelete={() => deleteMessage.mutate(message.id)}
          isDeleting={deleteMessage.isPending}
        />
      ))}
    </div>
  )
}

interface MessageCardProps {
  message: Message
  onDelete: () => void
  isDeleting: boolean
}

function MessageCard({ message, onDelete, isDeleting }: MessageCardProps) {
  return (
    <Card className={message.read ? '' : 'border-l-4 border-l-primary-500'}>
      <CardContent className="py-4">
        <div className="flex items-start justify-between">
          <div className="flex items-center gap-2 text-sm">
            <span className="font-medium">{message.from}</span>
            <ArrowRight className="h-4 w-4 text-neutral-400" />
            <span className="font-medium">{message.to}</span>
            {message.priority && message.priority !== 'normal' && (
              <Badge variant={priorityColors[message.priority]}>{message.priority}</Badge>
            )}
          </div>
          <div className="flex items-center gap-2">
            <span className="flex items-center gap-1 text-xs text-neutral-500">
              <Clock className="h-3 w-3" />
              {formatRelativeTime(message.timestamp)}
            </span>
            <Button
              variant="ghost"
              size="icon"
              onClick={onDelete}
              disabled={isDeleting}
              className="h-7 w-7 text-neutral-500 hover:text-error"
            >
              <Trash2 className="h-3 w-3" />
            </Button>
          </div>
        </div>
        <p className="mt-2 whitespace-pre-wrap text-sm">{message.content}</p>
      </CardContent>
    </Card>
  )
}
