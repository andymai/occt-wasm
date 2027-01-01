#pragma once

#include <TopoDS_Shape.hxx>
#include <gp_Pnt.hxx>

namespace occtwasm {

/// Whether a point that OCCT puts inside a solid is outside of it for certain.
/// `BRepClass3d_SolidClassifier` can miss the nearest hit of its ray on a
/// freeform face. It is right for the other solids, so they give false here,
/// as does a shape with more than one solid.
bool isOutside(const TopoDS_Shape& shape, const gp_Pnt& point);

} // namespace occtwasm
