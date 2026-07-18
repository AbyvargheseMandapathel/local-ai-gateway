import { useState, useEffect } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  DndContext,
  closestCenter,
  KeyboardSensor,
  PointerSensor,
  useSensor,
  useSensors,
} from "@dnd-kit/core";
import type { DragEndEvent } from "@dnd-kit/core";
import {
  arrayMove,
  SortableContext,
  sortableKeyboardCoordinates,
  verticalListSortingStrategy,
  useSortable,
} from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";

import { api } from "../api/client";
import type { Skill } from "../api/client";
import { Card } from "../components/Card";

function SortableSkillRow({
  skill,
  onToggle,
}: {
  skill: Skill;
  onToggle: (id: string, enabled: boolean) => void;
}) {
  const { attributes, listeners, setNodeRef, transform, transition } = useSortable({
    id: skill.id,
  });

  const style = {
    transform: CSS.Transform.toString(transform),
    transition,
  };

  return (
    <div
      ref={setNodeRef}
      style={style}
      className="flex items-center justify-between rounded-md border border-neutral-800 bg-neutral-900 px-4 py-3 cursor-default"
    >
      <div className="flex items-center gap-4">
        <button
          className="cursor-grab text-neutral-500 hover:text-neutral-300 focus:outline-none"
          {...attributes}
          {...listeners}
        >
          <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor">
            <path d="M8 6a2 2 0 1 1-4 0 2 2 0 0 1 4 0zm0 6a2 2 0 1 1-4 0 2 2 0 0 1 4 0zm0 6a2 2 0 1 1-4 0 2 2 0 0 1 4 0zm8-12a2 2 0 1 1-4 0 2 2 0 0 1 4 0zm0 6a2 2 0 1 1-4 0 2 2 0 0 1 4 0zm0 6a2 2 0 1 1-4 0 2 2 0 0 1 4 0z" />
          </svg>
        </button>
        <div>
          <p className="text-sm font-medium text-neutral-100">{skill.name}</p>
          <p className="text-xs text-neutral-500">position {skill.position}</p>
        </div>
      </div>
      <label className="flex items-center gap-2 text-xs text-neutral-400 cursor-pointer">
        <input
          type="checkbox"
          checked={skill.enabled}
          onChange={(e) => onToggle(skill.id, e.target.checked)}
        />
        enabled
      </label>
    </div>
  );
}

export default function Skills() {
  const qc = useQueryClient();
  const { data: skillsData } = useQuery({ queryKey: ["skills"], queryFn: api.skills.list });
  
  const [items, setItems] = useState<Skill[]>([]);
  const [newSkillName, setNewSkillName] = useState("");

  useEffect(() => {
    if (skillsData) setItems(skillsData);
  }, [skillsData]);

  const toggleMutation = useMutation({
    mutationFn: ({ id, enabled }: { id: string; enabled: boolean }) =>
      api.skills.setEnabled(id, enabled),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["skills"] }),
  });

  const reorderMutation = useMutation({
    mutationFn: (ordered_ids: string[]) => api.skills.updatePositions(ordered_ids),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["skills"] }),
  });

  const createMutation = useMutation({
    mutationFn: (name: string) => api.skills.create(name),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["skills"] });
      setNewSkillName("");
    },
  });

  const sensors = useSensors(
    useSensor(PointerSensor),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates })
  );

  const handleDragEnd = (event: DragEndEvent) => {
    const { active, over } = event;
    if (over && active.id !== over.id) {
      setItems((items) => {
        const oldIndex = items.findIndex((i) => i.id === active.id);
        const newIndex = items.findIndex((i) => i.id === over.id);
        const newArray = arrayMove(items, oldIndex, newIndex);
        
        // Save to DB
        reorderMutation.mutate(newArray.map(s => s.id));
        return newArray;
      });
    }
  };

  const handleCreate = (e: React.FormEvent) => {
    e.preventDefault();
    if (newSkillName.trim()) {
      createMutation.mutate(newSkillName.trim());
    }
  };

  return (
    <div className="flex flex-col gap-6">
      <h1 className="text-xl font-semibold text-neutral-100">Skills</h1>

      <Card title="Register Custom Skill">
        <form onSubmit={handleCreate} className="flex gap-4 items-center">
          <input
            type="text"
            className="rounded-md border border-neutral-700 bg-neutral-900 px-3 py-1.5 text-sm text-neutral-100 placeholder-neutral-500 focus:border-neutral-500 focus:outline-none w-64"
            placeholder="Skill Name (e.g. 'my_skill')"
            value={newSkillName}
            onChange={(e) => setNewSkillName(e.target.value)}
          />
          <button
            type="submit"
            disabled={!newSkillName.trim() || createMutation.isPending}
            className="rounded-md bg-neutral-100 px-4 py-1.5 text-sm font-medium text-neutral-900 disabled:opacity-50"
          >
            Add Skill
          </button>
        </form>
        <p className="mt-2 text-xs text-neutral-500">
          Note: Ensure the matching Rust skill code is compiled into your backend via lib.rs.
        </p>
      </Card>

      <Card title="Pipeline (executed in position order)">
        <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={handleDragEnd}>
          <SortableContext items={items} strategy={verticalListSortingStrategy}>
            <div className="flex flex-col gap-2">
              {items.map((s) => (
                <SortableSkillRow
                  key={s.id}
                  skill={s}
                  onToggle={(id, enabled) => toggleMutation.mutate({ id, enabled })}
                />
              ))}
            </div>
          </SortableContext>
        </DndContext>
      </Card>
    </div>
  );
}
