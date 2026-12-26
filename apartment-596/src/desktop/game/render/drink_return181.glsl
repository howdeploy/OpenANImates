
            if(dims.w>1.5){
                // Exact visible enamel shelf floor, not the outer white skin, glass, rails or lips.
                float plane=slot.y-.00050;
                if(assembly!=99 || kind!=49 || abs(localPoint.y-plane)>.00009 ||
                    !all(equal(ivec3(tint*255.+.5),ivec3(232,238,235))) ||
                    localPoint.x< -3.276 || localPoint.x> -3.210 ||
                    localPoint.z<3.583 || localPoint.z>4.153 || fridgeDoors.y<=.73) continue;
                float a=1.78*fridgeDoors.y;
                float c=cos(a),s=sin(a);
                vec2 wd=world.xz-slot.xz;
                vec2 q=vec2(c*wd.x-s*wd.y,s*wd.x+c*wd.y);
                vec2 radius=vec2(.019,clamp(dims.y,.024,.034));
                float edge=(length(q/radius)-1.)*radius.x;
                float aa=clamp(.68*max(length(rackDx181),length(rackDy181)),.00065,.00175);
                float outline=1.-smoothstep(.00065,.0019+aa,abs(edge));
                float inside=1.-smoothstep(-aa,aa,edge);
                float key=smoothstep(.00065,.0018+aa,edge)*(1.-smoothstep(.0025,.00335+aa,edge));
                weight=max(weight,slot.w*(.76*outline+.22*inside));
                border145=max(border145,slot.w*key);
                continue;
            }
