import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { api } from './client'
import type {
  SendMessageRequest,
  CreateTaskRequest,
  UpdateTaskRequest,
} from './types'

// Query Keys
export const queryKeys = {
  sessions: ['sessions'] as const,
  session: (id: string) => ['sessions', id] as const,
  messages: (filters?: { to?: string; from?: string }) => ['messages', filters] as const,
  message: (id: string) => ['messages', id] as const,
  tasks: (filters?: { status?: string; assignee?: string }) => ['tasks', filters] as const,
  task: (id: string) => ['tasks', id] as const,
  state: ['state'] as const,
  stateValue: (key: string) => ['state', key] as const,
  locks: ['locks'] as const,
  barriers: ['barriers'] as const,
  status: ['status'] as const,
  health: ['health'] as const,
  enterprise: ['enterprise'] as const,
}

// Sessions
export function useSessions() {
  return useQuery({
    queryKey: queryKeys.sessions,
    queryFn: () => api.getSessions(),
    refetchInterval: 30000, // 30 seconds
    staleTime: 15000,
  })
}

export function useSession(id: string) {
  return useQuery({
    queryKey: queryKeys.session(id),
    queryFn: () => api.getSession(id),
    enabled: !!id,
  })
}

export function useDeleteSession() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (id: string) => api.deleteSession(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.sessions })
    },
  })
}

// Messages
export function useMessages(filters?: { to?: string; from?: string }) {
  return useQuery({
    queryKey: queryKeys.messages(filters),
    queryFn: () => api.getMessages(filters),
    refetchInterval: 10000, // 10 seconds
    staleTime: 5000,
  })
}

export function useSendMessage() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (request: SendMessageRequest) => api.sendMessage(request),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['messages'] })
    },
  })
}

export function useDeleteMessage() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (id: string) => api.deleteMessage(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['messages'] })
    },
  })
}

// Tasks
export function useTasks(filters?: { status?: string; assignee?: string }) {
  return useQuery({
    queryKey: queryKeys.tasks(filters),
    queryFn: () => api.getTasks(filters),
    refetchInterval: 15000, // 15 seconds
    staleTime: 10000,
  })
}

export function useTask(id: string) {
  return useQuery({
    queryKey: queryKeys.task(id),
    queryFn: () => api.getTask(id),
    enabled: !!id,
  })
}

export function useCreateTask() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (request: CreateTaskRequest) => api.createTask(request),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['tasks'] })
    },
  })
}

export function useUpdateTask() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: ({ id, request }: { id: string; request: UpdateTaskRequest }) =>
      api.updateTask(id, request),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['tasks'] })
    },
  })
}

export function useDeleteTask() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (id: string) => api.deleteTask(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['tasks'] })
    },
  })
}

// State
export function useStateEntries() {
  return useQuery({
    queryKey: queryKeys.state,
    queryFn: () => api.getState(),
    refetchInterval: 30000,
    staleTime: 15000,
  })
}

export function useStateValue(key: string) {
  return useQuery({
    queryKey: queryKeys.stateValue(key),
    queryFn: () => api.getStateValue(key),
    enabled: !!key,
  })
}

export function useSetStateValue() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: ({ key, value }: { key: string; value: unknown }) =>
      api.setStateValue(key, value),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.state })
    },
  })
}

export function useDeleteStateValue() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (key: string) => api.deleteStateValue(key),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.state })
    },
  })
}

// Locks
export function useLocks() {
  return useQuery({
    queryKey: queryKeys.locks,
    queryFn: () => api.getLocks(),
    refetchInterval: 15000,
    staleTime: 10000,
  })
}

export function useBarriers() {
  return useQuery({
    queryKey: queryKeys.barriers,
    queryFn: () => api.getBarriers(),
    refetchInterval: 15000,
    staleTime: 10000,
  })
}

// Status
export function useSystemStatus() {
  return useQuery({
    queryKey: queryKeys.status,
    queryFn: () => api.getStatus(),
    refetchInterval: 60000, // 1 minute
    staleTime: 30000,
  })
}

export function useHealthCheck() {
  return useQuery({
    queryKey: queryKeys.health,
    queryFn: () => api.getHealth(),
    refetchInterval: 60000,
    staleTime: 30000,
  })
}

// Enterprise
export function useEnterpriseInfo() {
  return useQuery({
    queryKey: queryKeys.enterprise,
    queryFn: () => api.getEnterpriseInfo(),
    refetchInterval: 300000, // 5 minutes
    staleTime: 60000,
  })
}

export function useTriggerSync() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: () => api.triggerSync(),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.enterprise })
    },
  })
}

export function useRegisterTrial() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (email: string) => api.registerTrial(email),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.enterprise })
    },
  })
}
