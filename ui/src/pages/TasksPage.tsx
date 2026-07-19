import { useState } from 'react'
import {
  useTasks,
  useCreateTask,
  useUpdateTask,
  useDeleteTask,
  useSessions,
  type Task,
  type TaskStatus,
  type TaskPriority,
} from '@/api'
import { PageHeader, EmptyState } from '@/components'
import { Card, CardContent, CardHeader, CardTitle, Badge, Button, Input, Textarea, Select } from '@/components/ui'
import { ListTodo, Plus, RefreshCw, Trash2, Clock, User, CheckCircle, Circle, PlayCircle, XCircle } from 'lucide-react'
import { formatRelativeTime, cn } from '@/lib/utils'

const statusConfig: Record<TaskStatus, { icon: typeof Circle; color: 'default' | 'secondary' | 'success' | 'warning' | 'error' }> = {
  pending: { icon: Circle, color: 'secondary' },
  in_progress: { icon: PlayCircle, color: 'warning' },
  completed: { icon: CheckCircle, color: 'success' },
  failed: { icon: XCircle, color: 'error' },
  cancelled: { icon: XCircle, color: 'secondary' },
}

const priorityColors: Record<TaskPriority, 'secondary' | 'default' | 'warning' | 'error'> = {
  low: 'secondary',
  medium: 'default',
  high: 'warning',
  critical: 'error',
}

export function TasksPage() {
  const [creating, setCreating] = useState(false)

  return (
    <div className="p-6">
      <PageHeader
        title="Tasks"
        description="Task delegation and tracking"
        actions={
          <Button onClick={() => setCreating(!creating)}>
            <Plus className="mr-2 h-4 w-4" />
            Create Task
          </Button>
        }
      />

      {creating && <CreateTaskForm onClose={() => setCreating(false)} />}
      <TaskBoard />
    </div>
  )
}

function CreateTaskForm({ onClose }: { onClose: () => void }) {
  const { data: sessions } = useSessions()
  const createTask = useCreateTask()
  const [title, setTitle] = useState('')
  const [description, setDescription] = useState('')
  const [assignee, setAssignee] = useState('')
  const [priority, setPriority] = useState<TaskPriority>('medium')

  const handleCreate = async () => {
    if (!title.trim()) return

    await createTask.mutateAsync({
      title: title.trim(),
      description: description.trim() || undefined,
      assignee: assignee || undefined,
      priority,
    })

    setTitle('')
    setDescription('')
    setAssignee('')
    setPriority('medium')
    onClose()
  }

  return (
    <Card className="mb-6">
      <CardHeader>
        <CardTitle className="text-base">Create Task</CardTitle>
      </CardHeader>
      <CardContent className="space-y-4">
        <div>
          <label className="mb-1 block text-sm font-medium">Title</label>
          <Input
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            placeholder="Task title..."
          />
        </div>
        <div>
          <label className="mb-1 block text-sm font-medium">Description</label>
          <Textarea
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            placeholder="Optional description..."
            rows={3}
          />
        </div>
        <div className="grid gap-4 md:grid-cols-2">
          <div>
            <label className="mb-1 block text-sm font-medium">Assignee</label>
            <Select value={assignee} onChange={(e) => setAssignee(e.target.value)}>
              <option value="">Unassigned</option>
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
              onChange={(e) => setPriority(e.target.value as TaskPriority)}
            >
              <option value="low">Low</option>
              <option value="medium">Medium</option>
              <option value="high">High</option>
              <option value="critical">Critical</option>
            </Select>
          </div>
        </div>
        <div className="flex justify-end gap-2">
          <Button variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button
            onClick={handleCreate}
            disabled={!title.trim() || createTask.isPending}
            loading={createTask.isPending}
          >
            Create
          </Button>
        </div>
      </CardContent>
    </Card>
  )
}

function TaskBoard() {
  const { data: tasks, isLoading, error, refetch, isFetching } = useTasks()
  const updateTask = useUpdateTask()
  const deleteTask = useDeleteTask()

  if (isLoading) {
    return (
      <div className="grid gap-4 md:grid-cols-3">
        {['Pending', 'In Progress', 'Done'].map((col) => (
          <div key={col}>
            <h3 className="mb-4 font-semibold">{col}</h3>
            <div className="space-y-3">
              {[1, 2].map((i) => (
                <Card key={i} className="animate-pulse">
                  <CardContent className="py-3">
                    <div className="h-4 w-32 rounded bg-neutral-200 dark:bg-neutral-800" />
                    <div className="mt-2 h-3 w-24 rounded bg-neutral-200 dark:bg-neutral-800" />
                  </CardContent>
                </Card>
              ))}
            </div>
          </div>
        ))}
      </div>
    )
  }

  if (error) {
    return (
      <Card className="border-error">
        <CardContent className="py-4">
          <p className="text-error">Failed to load tasks: {error.message}</p>
          <Button variant="outline" className="mt-4" onClick={() => refetch()}>
            <RefreshCw className="mr-2 h-4 w-4" />
            Retry
          </Button>
        </CardContent>
      </Card>
    )
  }

  if (!tasks || tasks.length === 0) {
    return (
      <EmptyState
        icon={ListTodo}
        title="No tasks"
        description="Create your first task to delegate work between sessions."
      />
    )
  }

  const columns = {
    pending: tasks.filter((t) => t.status === 'pending'),
    in_progress: tasks.filter((t) => t.status === 'in_progress'),
    done: tasks.filter((t) => ['completed', 'failed', 'cancelled'].includes(t.status)),
  }

  const handleStatusChange = (taskId: string, status: TaskStatus) => {
    updateTask.mutate({ id: taskId, request: { status } })
  }

  return (
    <div>
      <div className="mb-4 flex justify-end">
        <Button variant="outline" size="sm" onClick={() => refetch()} disabled={isFetching}>
          <RefreshCw className={`mr-2 h-4 w-4 ${isFetching ? 'animate-spin' : ''}`} />
          Refresh
        </Button>
      </div>
      <div className="grid gap-6 md:grid-cols-3">
        <TaskColumn
          title="Pending"
          tasks={columns.pending}
          onStatusChange={handleStatusChange}
          onDelete={(id) => deleteTask.mutate(id)}
        />
        <TaskColumn
          title="In Progress"
          tasks={columns.in_progress}
          onStatusChange={handleStatusChange}
          onDelete={(id) => deleteTask.mutate(id)}
        />
        <TaskColumn
          title="Done"
          tasks={columns.done}
          onStatusChange={handleStatusChange}
          onDelete={(id) => deleteTask.mutate(id)}
        />
      </div>
    </div>
  )
}

interface TaskColumnProps {
  title: string
  tasks: Task[]
  onStatusChange: (id: string, status: TaskStatus) => void
  onDelete: (id: string) => void
}

function TaskColumn({ title, tasks, onStatusChange, onDelete }: TaskColumnProps) {
  return (
    <div>
      <h3 className="mb-4 flex items-center gap-2 font-semibold">
        {title}
        <Badge variant="secondary">{tasks.length}</Badge>
      </h3>
      <div className="space-y-3">
        {tasks.map((task) => (
          <TaskCard
            key={task.id}
            task={task}
            onStatusChange={onStatusChange}
            onDelete={onDelete}
          />
        ))}
      </div>
    </div>
  )
}

interface TaskCardProps {
  task: Task
  onStatusChange: (id: string, status: TaskStatus) => void
  onDelete: (id: string) => void
}

function TaskCard({ task, onStatusChange, onDelete }: TaskCardProps) {
  const { icon: StatusIcon, color } = statusConfig[task.status]

  return (
    <Card>
      <CardContent className="py-3">
        <div className="flex items-start justify-between">
          <div className="flex items-start gap-2">
            <StatusIcon className={cn('mt-0.5 h-4 w-4', color === 'success' && 'text-success', color === 'error' && 'text-error', color === 'warning' && 'text-warning')} />
            <div>
              <p className="text-sm font-medium">{task.title}</p>
              {task.description && (
                <p className="mt-1 text-xs text-neutral-500 line-clamp-2">{task.description}</p>
              )}
            </div>
          </div>
          <Button
            variant="ghost"
            size="icon"
            onClick={() => onDelete(task.id)}
            className="h-6 w-6 text-neutral-400 hover:text-error"
          >
            <Trash2 className="h-3 w-3" />
          </Button>
        </div>
        <div className="mt-3 flex items-center justify-between">
          <div className="flex items-center gap-2">
            <Badge variant={priorityColors[task.priority]} className="text-xs">
              {task.priority}
            </Badge>
            {task.assignee && (
              <span className="flex items-center gap-1 text-xs text-neutral-500">
                <User className="h-3 w-3" />
                {task.assignee}
              </span>
            )}
          </div>
          <span className="flex items-center gap-1 text-xs text-neutral-500">
            <Clock className="h-3 w-3" />
            {formatRelativeTime(task.created_at)}
          </span>
        </div>
        {task.status === 'pending' && (
          <Button
            variant="outline"
            size="sm"
            className="mt-3 w-full"
            onClick={() => onStatusChange(task.id, 'in_progress')}
          >
            Start
          </Button>
        )}
        {task.status === 'in_progress' && (
          <Button
            variant="outline"
            size="sm"
            className="mt-3 w-full"
            onClick={() => onStatusChange(task.id, 'completed')}
          >
            Complete
          </Button>
        )}
      </CardContent>
    </Card>
  )
}
