use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::fmt;
use crate::events::EventTarget;

pub type NodeRef = Rc<RefCell<Node>>;

#[derive(Debug, Clone, PartialEq)]
pub enum NodeKind {
    Document,
    Element { tag_name: String, attributes: Vec<(String, String)> },
    Text(String),
    Comment(String),
}

#[derive(Debug)]
pub struct Node {
    pub kind: NodeKind,
    pub parent: Option<Weak<RefCell<Node>>>,
    pub children: Vec<NodeRef>,
    pub event_target: EventTarget,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomError {
    HierarchyRequest,
    InvalidNode,
}

impl fmt::Display for DomError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HierarchyRequest => f.write_str("The operation would create a DOM tree cycle"),
            Self::InvalidNode => f.write_str("The operation is not valid for this node type"),
        }
    }
}

impl std::error::Error for DomError {}

impl Node {
    pub fn new(kind: NodeKind) -> NodeRef {
        Rc::new(RefCell::new(Self {
            kind,
            parent: None,
            children: Vec::new(),
            event_target: EventTarget::new(),
        }))
    }

    /// Append a child, moving it from its previous parent if necessary.
    /// This compatibility wrapper ignores hierarchy errors; call try_append
    /// when the caller needs to report invalid tree operations.
    pub fn append(parent: &NodeRef, child: NodeRef) {
        let _ = Self::try_append(parent, child);
    }

    pub fn try_append(parent: &NodeRef, child: NodeRef) -> Result<(), DomError> {
        if Rc::ptr_eq(parent, &child) || Self::is_inclusive_ancestor(&child, parent) {
            return Err(DomError::HierarchyRequest);
        }

        Self::detach(&child);
        Self::link_event_parent(parent, &child)?;
        child.borrow_mut().parent = Some(Rc::downgrade(parent));
        parent.borrow_mut().children.push(child);
        Ok(())
    }

    pub fn insert_before(
        parent: &NodeRef,
        child: NodeRef,
        reference: Option<&NodeRef>,
    ) -> Result<(), DomError> {
        if Rc::ptr_eq(parent, &child) || Self::is_inclusive_ancestor(&child, parent) {
            return Err(DomError::HierarchyRequest);
        }
        if reference.is_some_and(|reference| Rc::ptr_eq(reference, &child)) {
            return Ok(());
        }

        let mut index = if let Some(reference) = reference {
            parent
                .borrow()
                .children
                .iter()
                .position(|candidate| Rc::ptr_eq(candidate, reference))
                .ok_or(DomError::InvalidNode)?
        } else {
            parent.borrow().children.len()
        };

        if Self::parent(&child).is_some_and(|old_parent| Rc::ptr_eq(&old_parent, parent)) {
            let old_index = parent
                .borrow()
                .children
                .iter()
                .position(|candidate| Rc::ptr_eq(candidate, &child));
            if old_index.is_some_and(|old_index| old_index < index) {
                index = index.saturating_sub(1);
            }
        }

        Self::detach(&child);
        Self::link_event_parent(parent, &child)?;
        let adjusted_index = index.min(parent.borrow().children.len());
        child.borrow_mut().parent = Some(Rc::downgrade(parent));
        parent.borrow_mut().children.insert(adjusted_index, child);
        Ok(())
    }

    pub fn detach(node: &NodeRef) -> bool {
        let parent = node.borrow().parent.as_ref().and_then(Weak::upgrade);
        let event_target = node.borrow().event_target.clone();
        let Some(parent) = parent else {
            node.borrow_mut().parent = None;
            let _ = event_target.set_parent(None);
            return false;
        };

        parent.borrow_mut().children.retain(|child| !Rc::ptr_eq(child, node));
        node.borrow_mut().parent = None;
        let _ = event_target.set_parent(None);
        true
    }

    fn link_event_parent(parent: &NodeRef, child: &NodeRef) -> Result<(), DomError> {
        let parent_target = parent.borrow().event_target.clone();
        let child_target = child.borrow().event_target.clone();
        child_target
            .set_parent(Some(&parent_target))
            .map_err(|_| DomError::HierarchyRequest)
    }

    pub fn event_target(node: &NodeRef) -> EventTarget {
        node.borrow().event_target.clone()
    }

    pub fn parent(node: &NodeRef) -> Option<NodeRef> {
        node.borrow().parent.as_ref().and_then(Weak::upgrade)
    }

    pub fn text_content(node: &NodeRef) -> String {
        let borrowed = node.borrow();
        match &borrowed.kind {
            NodeKind::Text(text) => text.clone(),
            NodeKind::Comment(_) => String::new(),
            _ => borrowed.children.iter().map(Self::text_content).collect::<Vec<_>>().join(""),
        }
    }

    pub fn set_text_content(node: &NodeRef, value: impl Into<String>) -> Result<(), DomError> {
        let value = value.into();
        let old_children = {
            let mut borrowed = node.borrow_mut();
            match &mut borrowed.kind {
                NodeKind::Text(text) => {
                    *text = value;
                    return Ok(());
                }
                NodeKind::Comment(comment) => {
                    *comment = value;
                    return Ok(());
                }
                NodeKind::Document | NodeKind::Element { .. } => {
                    std::mem::take(&mut borrowed.children)
                }
            }
        };

        for child in old_children {
            child.borrow_mut().parent = None;
            let event_target = child.borrow().event_target.clone();
            event_target.set_parent(None).map_err(|_| DomError::HierarchyRequest)?;
        }

        if !value.is_empty() {
            let child = Self::new(NodeKind::Text(value));
            child.borrow_mut().parent = Some(Rc::downgrade(node));
            Self::link_event_parent(node, &child)?;
            node.borrow_mut().children.push(child);
        }
        Ok(())
    }

    pub fn attribute(node: &NodeRef, name: &str) -> Option<String> {
        let name = name.to_ascii_lowercase();
        let borrowed = node.borrow();
        let NodeKind::Element { attributes, .. } = &borrowed.kind else {
            return None;
        };
        attributes
            .iter()
            .find(|(attribute, _)| attribute.eq_ignore_ascii_case(&name))
            .map(|(_, value)| value.clone())
    }

    pub fn set_attribute(node: &NodeRef, name: &str, value: impl Into<String>) -> Result<(), DomError> {
        let name = name.trim().to_ascii_lowercase();
        if name.is_empty() || name.chars().any(char::is_whitespace) {
            return Err(DomError::InvalidNode);
        }
        let value = value.into();
        let mut borrowed = node.borrow_mut();
        let NodeKind::Element { attributes, .. } = &mut borrowed.kind else {
            return Err(DomError::InvalidNode);
        };

        if let Some((_, current_value)) = attributes
            .iter_mut()
            .find(|(attribute, _)| attribute.eq_ignore_ascii_case(&name))
        {
            *current_value = value;
        } else {
            attributes.push((name, value));
        }
        Ok(())
    }

    pub fn remove_attribute(node: &NodeRef, name: &str) -> Result<bool, DomError> {
        let name = name.to_ascii_lowercase();
        let mut borrowed = node.borrow_mut();
        let NodeKind::Element { attributes, .. } = &mut borrowed.kind else {
            return Err(DomError::InvalidNode);
        };
        let original_len = attributes.len();
        attributes.retain(|(attribute, _)| !attribute.eq_ignore_ascii_case(&name));
        Ok(attributes.len() != original_len)
    }

    fn is_inclusive_ancestor(candidate: &NodeRef, node: &NodeRef) -> bool {
        let mut current = Some(node.clone());
        while let Some(ancestor) = current {
            if Rc::ptr_eq(candidate, &ancestor) {
                return true;
            }
            current = Self::parent(&ancestor);
        }
        false
    }

    pub fn find_by_id(root: &NodeRef, id: &str) -> Option<NodeRef> {
        let borrowed = root.borrow();
        if let NodeKind::Element { attributes, .. } = &borrowed.kind {
            if attributes.iter().any(|(name, value)| name.eq_ignore_ascii_case("id") && value == id) {
                return Some(root.clone());
            }
        }
        let children = borrowed.children.clone();
        drop(borrowed);
        children.iter().find_map(|child| Self::find_by_id(child, id))
    }

    pub fn find_by_tag(root: &NodeRef, tag: &str, output: &mut Vec<NodeRef>) {
        let borrowed = root.borrow();
        if matches!(&borrowed.kind, NodeKind::Element { tag_name, .. } if tag_name.eq_ignore_ascii_case(tag)) {
            output.push(root.clone());
        }
        let children = borrowed.children.clone();
        drop(borrowed);
        for child in children {
            Self::find_by_tag(&child, tag, output);
        }
    }
}

#[derive(Debug)]
pub struct Document {
    pub root: NodeRef,
}

impl Default for Document {
    fn default() -> Self {
        Self { root: Node::new(NodeKind::Document) }
    }
}

impl Document {
    pub fn title_text(&self) -> Option<String> {
        let mut titles = Vec::new();
        Node::find_by_tag(&self.root, "title", &mut titles);
        titles.first().map(|title| Node::text_content(title).trim().to_owned())
    }

    pub fn get_element_by_id(&self, id: &str) -> Option<NodeRef> {
        Node::find_by_id(&self.root, id)
    }

    pub fn get_elements_by_tag_name(&self, tag: &str) -> Vec<NodeRef> {
        let mut output = Vec::new();
        Node::find_by_tag(&self.root, tag, &mut output);
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element(tag: &str) -> NodeRef {
        Node::new(NodeKind::Element {
            tag_name: tag.into(),
            attributes: Vec::new(),
        })
    }

    #[test]
    fn appending_moves_a_node_from_its_previous_parent() {
        let first = element("main");
        let second = element("section");
        let child = element("p");
        Node::append(&first, child.clone());
        Node::try_append(&second, child.clone()).unwrap();

        assert!(first.borrow().children.is_empty());
        assert!(Rc::ptr_eq(&Node::parent(&child).unwrap(), &second));
    }

    #[test]
    fn parent_cycle_creation_is_rejected() {
        let parent = element("div");
        let child = element("span");
        Node::try_append(&parent, child.clone()).unwrap();
        assert_eq!(Node::try_append(&child, parent.clone()), Err(DomError::HierarchyRequest));
        assert_eq!(Node::try_append(&parent, parent.clone()), Err(DomError::HierarchyRequest));
    }

    #[test]
    fn insert_before_preserves_child_order() {
        let parent = element("div");
        let first = element("a");
        let second = element("b");
        let third = element("c");
        Node::append(&parent, first.clone());
        Node::append(&parent, third.clone());
        Node::insert_before(&parent, second.clone(), Some(&third)).unwrap();

        let children = parent.borrow().children.clone();
        assert!(Rc::ptr_eq(&children[0], &first));
        assert!(Rc::ptr_eq(&children[1], &second));
        assert!(Rc::ptr_eq(&children[2], &third));
    }

    #[test]
    fn insert_before_reorders_existing_siblings_correctly() {
        let parent = element("div");
        let first = element("a");
        let second = element("b");
        let third = element("c");
        Node::append(&parent, first.clone());
        Node::append(&parent, second.clone());
        Node::append(&parent, third.clone());
        Node::insert_before(&parent, first.clone(), Some(&third)).unwrap();

        let children = parent.borrow().children.clone();
        assert!(Rc::ptr_eq(&children[0], &second));
        assert!(Rc::ptr_eq(&children[1], &first));
        assert!(Rc::ptr_eq(&children[2], &third));
    }

    #[test]
    fn attributes_can_be_read_updated_and_removed_case_insensitively() {
        let node = element("input");
        Node::set_attribute(&node, "DATA-ID", "one").unwrap();
        assert_eq!(Node::attribute(&node, "data-id").as_deref(), Some("one"));
        Node::set_attribute(&node, "data-id", "two").unwrap();
        assert_eq!(Node::attribute(&node, "DATA-ID").as_deref(), Some("two"));
        assert!(Node::remove_attribute(&node, "Data-Id").unwrap());
        assert_eq!(Node::attribute(&node, "data-id"), None);
    }

    #[test]
    fn text_content_replaces_descendants_and_updates_text_nodes() {
        let root = element("div");
        let child = Node::new(NodeKind::Text("old".into()));
        Node::append(&root, child.clone());
        Node::set_text_content(&root, "new content").unwrap();
        assert_eq!(Node::text_content(&root), "new content");
        assert!(Node::parent(&child).is_none());
        Node::set_text_content(&child, "updated detached node").unwrap();
        assert_eq!(Node::text_content(&child), "updated detached node");
    }

    #[test]
    fn events_bubble_through_the_same_parent_chain_as_dom_nodes() {
        let document = Document::default();
        let root = element("main");
        let button = element("button");
        Node::append(&document.root, root.clone());
        Node::append(&root, button.clone());

        let calls = Rc::new(RefCell::new(0));
        let observed = calls.clone();
        Node::event_target(&root).add_event_listener("click", false, false, move |_| {
            *observed.borrow_mut() += 1;
        });
        let mut event = crate::events::Event::new("click", true, true);
        Node::event_target(&button).dispatch_event(&mut event).unwrap();
        assert_eq!(*calls.borrow(), 1);
    }

    #[test]
    fn replacing_text_content_detaches_old_event_targets_from_the_parent() {
        let root = element("div");
        let child = element("span");
        let grandchild = element("b");
        Node::append(&root, child.clone());
        Node::append(&child, grandchild.clone());

        let calls = Rc::new(RefCell::new(0));
        let observed = calls.clone();
        Node::event_target(&root).add_event_listener("click", false, false, move |_| {
            *observed.borrow_mut() += 1;
        });

        Node::set_text_content(&root, "replacement").unwrap();
        let mut event = crate::events::Event::new("click", true, false);
        Node::event_target(&grandchild).dispatch_event(&mut event).unwrap();
        assert_eq!(*calls.borrow(), 0);
        assert!(Node::parent(&child).is_none());
    }

    #[test]
    fn document_queries_find_ids_tags_and_title_text() {
        let document = Document::default();
        let html = element("html");
        let title = element("title");
        Node::append(&title, Node::new(NodeKind::Text("Lucid".into())));
        let body = element("body");
        let main = element("main");
        Node::set_attribute(&main, "id", "root").unwrap();
        Node::append(&html, title);
        Node::append(&main, Node::new(NodeKind::Text("Hello".into())));
        Node::append(&body, main.clone());
        Node::append(&html, body);
        Node::append(&document.root, html);

        assert_eq!(document.title_text().as_deref(), Some("Lucid"));
        assert!(Rc::ptr_eq(&document.get_element_by_id("root").unwrap(), &main));
        assert_eq!(document.get_elements_by_tag_name("main").len(), 1);
    }
}
