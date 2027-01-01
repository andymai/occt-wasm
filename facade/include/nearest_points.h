#pragma once

#include <TopoDS_Shape.hxx>
#include <gp_Pnt.hxx>

#include <optional>

namespace occtwasm {

struct NearestPoints {
    double distance;
    gp_Pnt onA;
    gp_Pnt onB;
};

/// The distance of two shapes and one pair of points that are that far apart,
/// or nothing when OCCT finds none, for example for a shape without geometry.
std::optional<NearestPoints> nearestPoints(const TopoDS_Shape& a, const TopoDS_Shape& b);

} // namespace occtwasm
