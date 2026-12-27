use std::borrow::Cow;

/// One member kind of a D-Bus interface an [`InterfaceXml`] filter
/// decides on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterfaceMember {
    /// A `<method>` node.
    Method,
    /// A `<property>` node.
    Property,
}

/// A canonical D-Bus interface introspection document being filtered
/// down to the members a capability set honors - the machinery behind
/// the `*Capabilities::interface_xml` methods of the `io.smearor.*`
/// model crates.
///
/// The filter cuts member nodes out of the document's lines rather
/// than regenerating XML, so a keep-everything predicate stays
/// byte-identical to the canonical file and subsets remain minimal
/// diffs: a dropped `<method>` block goes through its `</method>`
/// line (`<method .../>` self-closes alone), a dropped `<property/>`
/// line takes the `<annotation>` lines trailing it.
pub struct InterfaceXml(&'static str);

impl InterfaceXml {
    /// Wraps a canonical introspection document.
    pub const fn new(canonical: &'static str) -> Self {
        Self(canonical)
    }

    /// The document restricted to the members `keep` accepts - invoked
    /// as `keep(member, name)` with `name` the member's `name`
    /// attribute.
    pub fn filter(&self, keep: impl Fn(InterfaceMember, &str) -> bool) -> Cow<'static, str> {
        let mut xml = String::with_capacity(self.0.len());
        // Inside a dropped `<method>` node, resp. in the `<annotation>`
        // block trailing a dropped `<property/>` line.
        let mut dropping: Option<InterfaceMember> = None;
        for line in self.0.lines() {
            let member = line.trim_start();
            match dropping {
                Some(InterfaceMember::Method) => {
                    if member.starts_with("</method>") {
                        dropping = None;
                    }
                    continue;
                }
                Some(InterfaceMember::Property) => {
                    if member.starts_with("<annotation") {
                        continue;
                    }
                    dropping = None;
                }
                None => {}
            }
            if let Some(name) = member_name(member, "method")
                && !keep(InterfaceMember::Method, name)
            {
                // `<method .../>` self-closes - no `</method>` follows.
                if !member.ends_with("/>") {
                    dropping = Some(InterfaceMember::Method);
                }
                continue;
            }
            if let Some(name) = member_name(member, "property")
                && !keep(InterfaceMember::Property, name)
            {
                dropping = Some(InterfaceMember::Property);
                continue;
            }
            xml.push_str(line);
            xml.push('\n');
        }
        Cow::Owned(xml)
    }
}

/// The `name` attribute of a `<method name="..">`/`<property name=".."`
/// opening tag, when `line` is one.
fn member_name<'a>(line: &'a str, tag: &str) -> Option<&'a str> {
    line.strip_prefix("<")?
        .strip_prefix(tag)?
        .trim_start()
        .strip_prefix("name=\"")?
        .split('"')
        .next()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal document: three-line method blocks, one self-closing
    /// method, properties with a trailing annotation each, a signal.
    const DOC: &str = concat!(
        "<node>\n",
        "  <interface name=\"io.smearor.Example1\">\n",
        "    <method name=\"SetFill\">\n",
        "      <arg name=\"value\" type=\"b\" direction=\"in\"/>\n",
        "    </method>\n",
        "    <method name=\"ClearFill\"/>\n",
        "    <property name=\"Fill\" type=\"b\" access=\"readwrite\"/>\n",
        "      <annotation name=\"a\" value=\"1\"/>\n",
        "    <property name=\"Tilt\" type=\"d\" access=\"readwrite\"/>\n",
        "      <annotation name=\"a\" value=\"1\"/>\n",
        "    <signal name=\"FillChanged\">\n",
        "      <arg name=\"fill\" type=\"b\"/>\n",
        "    </signal>\n",
        "  </interface>\n",
        "</node>\n",
    );

    #[test]
    fn keeping_everything_stays_byte_identical() {
        assert_eq!(&*InterfaceXml::new(DOC).filter(|_, _| true), DOC);
    }

    #[test]
    fn dropped_members_take_their_blocks_with_them() {
        let xml = InterfaceXml::new(DOC).filter(|member, name| match member {
            InterfaceMember::Method => name != "SetFill" && name != "ClearFill",
            InterfaceMember::Property => name != "Fill",
        });
        assert!(!xml.contains("SetFill"));
        assert!(!xml.contains("ClearFill"));
        // The self-closing `<method/>` ends itself - the following
        // property line is not swallowed.
        assert!(xml.contains("<property name=\"Tilt\""));
        assert!(!xml.contains("<property name=\"Fill\""));
        // The dropped property's annotation goes with it.
        assert_eq!(xml.matches("<annotation").count(), 1);
        // Signals are no filter members - they always survive.
        assert!(xml.contains("<signal name=\"FillChanged\">"));
    }
}
